use crate::model::MagnetLink;

pub struct ParsedMagnets {
    pub links: Vec<MagnetLink>,
    pub total_found: usize,
    pub max_size_mb: f64,
}

pub fn parse_magnets(body: &str, all: bool) -> Option<Vec<MagnetLink>> {
    parse_magnets_detailed(body, all).map(|parsed| parsed.links)
}

pub fn parse_magnets_detailed(body: &str, all: bool) -> Option<ParsedMagnets> {
    let link_re =
        regex::Regex::new(r#"(?i)magnet:\?xt=urn:btih:[A-F0-9]+&dn=[^&"']+"#).ok()?;
    let size_re = regex::Regex::new(r"\d+(?:\.\d+)?[GM]B").ok()?;
    let mut links = Vec::new();
    for found in link_re.find_iter(body) {
        let link = found.as_str().to_string();
        if !links.contains(&link) {
            links.push(link);
        }
    }
    let sizes: Vec<&str> = size_re.find_iter(body).map(|item| item.as_str()).collect();
    if links.is_empty() || sizes.is_empty() {
        return None;
    }
    let mut pairs = Vec::new();
    for (link, size) in links.into_iter().zip(sizes.into_iter()) {
        pairs.push((link, size_to_mb(size), size.to_string()));
    }
    if pairs.is_empty() {
        return None;
    }
    let total_found = pairs.len();
    let max_size_mb = pairs
        .iter()
        .map(|item| item.1)
        .fold(0.0_f64, f64::max);
    if all {
        return Some(ParsedMagnets {
            links: pairs
                .into_iter()
                .map(|(link, _, label)| MagnetLink { link, size: label })
                .collect(),
            total_found,
            max_size_mb,
        });
    }
    let best = pairs
        .into_iter()
        .max_by(|left, right| left.1.partial_cmp(&right.1).unwrap_or(std::cmp::Ordering::Equal))?;
    Some(ParsedMagnets {
        links: vec![MagnetLink {
            link: best.0,
            size: format_size(best.1),
        }],
        total_found,
        max_size_mb,
    })
}

fn size_to_mb(label: &str) -> f64 {
    let number = label
        .trim_end_matches("GB")
        .trim_end_matches("MB")
        .parse::<f64>()
        .unwrap_or(0.0);
    if label.contains("GB") {
        number * 1024.0
    } else {
        number
    }
}

fn format_size(size_in_mb: f64) -> String {
    if size_in_mb >= 1024.0 {
        format!("{:.2}GB", size_in_mb / 1024.0)
    } else {
        format!("{:.2}MB", size_in_mb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_largest_magnet_by_default() {
        let body = r#"
          <a href="magnet:?xt=urn:btih:AAA&dn=small">1.50GB</a>
          <a href="magnet:?xt=urn:btih:BBB&dn=big">3.00GB</a>
          <a href="magnet:?xt=urn:btih:CCC&dn=mid">800MB</a>
        "#;
        let magnets = parse_magnets(body, false).unwrap();
        assert_eq!(magnets.len(), 1);
        assert!(magnets[0].link.contains("BBB"));
        assert_eq!(magnets[0].size, "3.00GB");
    }

    #[test]
    fn keeps_every_magnet_when_requested() {
        let body = r#""magnet:?xt=urn:btih:AAA&dn=a" 1GB "magnet:?xt=urn:btih:BBB&dn=b" 2MB"#;
        let magnets = parse_magnets(body, true).unwrap();
        assert_eq!(magnets.len(), 2);
        assert_eq!(magnets[1].size, "2MB");
    }
}
