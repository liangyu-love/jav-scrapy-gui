use scraper::{Html, Selector};

use crate::error::{Error, Result};
use crate::model::Metadata;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexCard {
    pub href: String,
    pub release_date: Option<String>,
    pub tags: Vec<String>,
    pub hot_hint: u32,
}

pub fn parse_page_links(html: &str) -> Vec<String> {
    parse_page_cards(html)
        .into_iter()
        .map(|card| card.href)
        .collect()
}

pub fn parse_page_cards(html: &str) -> Vec<IndexCard> {
    if html.trim().is_empty() {
        return Vec::new();
    }
    let document = Html::parse_document(html);
    let selector = Selector::parse("a.movie-box").expect("movie-box selector");
    let tag_selector = Selector::parse(".item-tag button, .item-tag span").expect("tag selector");
    let date_selector = Selector::parse("date").expect("date selector");
    let date_re = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}$").expect("date regex");

    document
        .select(&selector)
        .filter_map(|element| {
            let href = element.value().attr("href")?.trim();
            if href.is_empty() {
                return None;
            }
            let mut tags = Vec::new();
            let mut hot_hint = 0u32;
            for tag_el in element.select(&tag_selector) {
                let text = tag_el.text().collect::<String>().trim().to_string();
                if text.is_empty() || tags.contains(&text) {
                    continue;
                }
                if text.contains("字幕") {
                    hot_hint += 40;
                } else if text.contains("高清") || text.eq_ignore_ascii_case("hd") {
                    hot_hint += 15;
                } else if text.contains("新種") || text.contains("新种") {
                    hot_hint += 15;
                }
                tags.push(text);
            }
            let release_date = element
                .select(&date_selector)
                .map(|el| el.text().collect::<String>().trim().to_string())
                .find(|text| date_re.is_match(text));
            Some(IndexCard {
                href: href.to_string(),
                release_date,
                tags,
                hot_hint,
            })
        })
        .collect()
}

pub fn parse_star_profile_url(html: &str, query: &str) -> Option<String> {
    if html.trim().is_empty() {
        return None;
    }
    let document = Html::parse_document(html);
    let selector = Selector::parse("a.avatar-box").expect("avatar-box selector");
    let target = query.trim().to_lowercase();
    let mut first_star = None;
    for element in document.select(&selector) {
        let Some(href) = element.value().attr("href").map(str::trim) else {
            continue;
        };
        if !href.contains("/star/") {
            continue;
        }
        if first_star.is_none() {
            first_star = Some(href.to_string());
        }
        let text = element.text().collect::<String>().trim().to_lowercase();
        if text == target || (!target.is_empty() && text.contains(&target)) {
            return Some(href.to_string());
        }
    }
    first_star
}

pub fn resolve_link(page_url: &str, href: &str) -> String {
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }
    url::Url::parse(page_url)
        .ok()
        .and_then(|base| base.join(href).ok())
        .map(|url| url.to_string())
        .unwrap_or_else(|| href.to_string())
}

pub fn parse_metadata(html: &str) -> Result<Metadata> {
    if html.trim().is_empty() {
        return Err(Error::message("详情页 HTML 为空"));
    }
    let document = Html::parse_document(html);
    let script_selector = Selector::parse("body script").expect("script selector");
    let body_scripts: Vec<String> = document
        .select(&script_selector)
        .map(|element| element.inner_html())
        .collect();
    let all_scripts = if body_scripts.is_empty() {
        let any_script = Selector::parse("script").expect("any script selector");
        document
            .select(&any_script)
            .map(|element| element.inner_html())
            .collect()
    } else {
        body_scripts
    };
    if all_scripts.is_empty() {
        return Err(Error::message("详情页里没有可解析的脚本"));
    }

    let mut ordered_scripts = all_scripts
        .get(2)
        .into_iter()
        .chain(all_scripts.get(1).into_iter())
        .chain(all_scripts.first().into_iter())
        .chain(all_scripts.iter());

    let (gid, uc, img) = ordered_scripts
        .find_map(|script| {
            let gid = capture(script, r"gid\s*=\s*(\d+)").ok()?;
            let uc = capture(script, r"uc\s*=\s*(\d+)").ok()?;
            let img = capture(script, r#"img\s*=\s*['"]([^'"]+)['"]"#).ok()?;
            Some((gid, uc, img))
        })
        .ok_or_else(|| Error::message("详情页脚本里缺少 gid/uc/img 字段"))?;
    let title_selector = Selector::parse("h3").expect("h3 selector");
    let title = document
        .select(&title_selector)
        .next()
        .map(|element| element.text().collect::<String>())
        .unwrap_or_default()
        .trim()
        .to_string();

    Ok(Metadata {
        title,
        gid,
        img,
        uc,
        category: parse_categories(&document),
        actress: parse_actresses(&document),
    })
}

pub fn parse_categories_html(html: &str) -> Vec<String> {
    parse_categories(&Html::parse_document(html))
}

pub fn parse_actresses_html(html: &str) -> Vec<String> {
    parse_actresses(&Html::parse_document(html))
}

fn parse_categories(document: &Html) -> Vec<String> {
    let selector = Selector::parse("span.genre label a").expect("genre selector");
    document
        .select(&selector)
        .map(|element| element.text().collect::<String>().trim().to_string())
        .filter(|text| !text.is_empty())
        .collect()
}

fn parse_actresses(document: &Html) -> Vec<String> {
    let selector = Selector::parse(".star-name a").expect("actress selector");
    document
        .select(&selector)
        .map(|element| element.text().collect::<String>().trim().to_string())
        .filter(|text| !text.is_empty())
        .collect()
}

pub fn extract_anti_block_urls(html: &str) -> Vec<String> {
    let document = Html::parse_document(html);
    let selector = Selector::parse(".alert.alert-info .text-center").expect("alert selector");
    let strong_selector = Selector::parse("strong").expect("strong selector");
    let link_selector = Selector::parse("a").expect("link selector");
    let mut urls = Vec::new();
    for block in document.select(&selector) {
        let label = block
            .select(&strong_selector)
            .next()
            .map(|element| element.text().collect::<String>())
            .unwrap_or_default();
        if !label.contains("防屏蔽地址") {
            continue;
        }
        if let Some(href) = block
            .select(&link_selector)
            .next()
            .and_then(|element| element.value().attr("href"))
        {
            let href = href.trim();
            if !href.is_empty() && !urls.iter().any(|existing| existing == href) {
                urls.push(href.to_string());
            }
        }
    }
    urls
}

fn capture(text: &str, pattern: &str) -> Result<String> {
    let regex = regex::Regex::new(pattern).expect("static regex");
    regex
        .captures(text)
        .and_then(|caps| caps.get(1))
        .map(|value| value.as_str().to_string())
        .ok_or_else(|| Error::message(format!("脚本里缺少字段: {pattern}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"
    <html><body>
      <a class="movie-box" href="https://example.test/ABC-123">one</a>
      <a class="movie-box" href="/DEF-9">two</a>
      <a href="/skip">no</a>
    </body></html>
    "#;

    const DETAIL: &str = r#"
    <html><body>
      <h3>ABC-123 标题</h3>
      <script>var unused = 1;</script>
      <script>var still = 2;</script>
      <script>
        var gid = 4242;
        var uc = 7;
        var img = '/pics/cover/abc.jpg';
      </script>
      <span class="genre"><label><a href="/genre/a">剧情</a></label></span>
      <span class="genre"><label><a href="/genre/b">单体</a></label></span>
      <div class="star-name"><a href="/star/1">演员甲</a></div>
    </body></html>
    "#;

    #[test]
    fn reads_film_links() {
        assert_eq!(
            parse_page_links(PAGE),
            vec![
                "https://example.test/ABC-123".to_string(),
                "/DEF-9".to_string()
            ]
        );
        assert_eq!(
            resolve_link("https://example.test/page/2", "/DEF-9"),
            "https://example.test/DEF-9"
        );
    }

    #[test]
    fn reads_metadata_categories_and_actresses() {
        let metadata = parse_metadata(DETAIL).unwrap();
        assert_eq!(metadata.gid, "4242");
        assert_eq!(metadata.uc, "7");
        assert_eq!(metadata.img, "/pics/cover/abc.jpg");
        assert_eq!(metadata.title, "ABC-123 标题");
        assert_eq!(metadata.category, vec!["剧情", "单体"]);
        assert_eq!(metadata.actress, vec!["演员甲"]);
    }

    #[test]
    fn finds_metadata_even_when_extra_scripts_shift_index() {
        let html = r#"
        <html><body>
          <h3>XYZ-999 Extra Scripts</h3>
          <script>console.log('a');</script>
          <script>console.log('b');</script>
          <script>console.log('analytics');</script>
          <script>
            var gid = 777;
            var uc = 0;
            var img = "https://cdn.example.test/cover.jpg";
          </script>
        </body></html>
        "#;
        let metadata = parse_metadata(html).unwrap();
        assert_eq!(metadata.gid, "777");
        assert_eq!(metadata.uc, "0");
        assert_eq!(metadata.img, "https://cdn.example.test/cover.jpg");
        assert_eq!(metadata.title, "XYZ-999 Extra Scripts");
    }

    #[test]
    fn reads_anti_block_urls() {
        let html = r#"
        <div class="alert alert-info">
          <div class="col-xs-12 text-center">
            <strong>防屏蔽地址</strong>
            <a href="https://mirror.example">go</a>
          </div>
          <div class="col-xs-12 text-center">
            <strong>防屏蔽地址</strong>
            <a href="https://mirror.example">dup</a>
          </div>
          <div class="text-center"><strong>其他</strong><a href="https://no.example">x</a></div>
        </div>
        "#;
        assert_eq!(
            extract_anti_block_urls(html),
            vec!["https://mirror.example".to_string()]
        );
    }
}
