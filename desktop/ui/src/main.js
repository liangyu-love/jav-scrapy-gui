import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { ICONS, hydrateIcons } from './icons.js';

const hasTauri = typeof window !== 'undefined' && Boolean(window.__TAURI_INTERNALS__);

window.javLauncher = {
  selectOutput: () => (hasTauri ? invoke('select_output') : Promise.resolve(null)),
  openPath: (targetPath) =>
    hasTauri ? invoke('open_path', { targetPath }) : Promise.resolve({ ok: false, error: '仅桌面端支持打开文件夹' }),
  openExternal: (targetUrl) =>
    hasTauri ? invoke('open_external', { targetUrl }) : Promise.resolve({ ok: false, error: '仅桌面端支持外部调用' }),
  startCrawl: (args) =>
    hasTauri ? invoke('start_crawl', { args }) : Promise.resolve({ ok: false, error: '请在桌面端启动抓取任务' }),
  startUpdate: () =>
    hasTauri ? invoke('start_update') : Promise.resolve({ ok: false, error: '请在桌面端更新防屏蔽地址' }),
  startRepairPosters: (payload) =>
    hasTauri ? invoke('start_repair_posters', payload) : Promise.resolve({ ok: false, error: '仅桌面端支持补全封面' }),
  stopProcess: () =>
    hasTauri ? invoke('stop_job') : Promise.resolve({ ok: false, error: '没有正在运行的任务' }),
  updateFilmState: (payload) =>
    hasTauri ? invoke('update_film_state', payload) : Promise.resolve({ ok: true }),
  deleteFilms: (payload) =>
    hasTauri ? invoke('delete_films_cmd', payload) : Promise.resolve({ ok: false, error: '仅桌面端支持删除' }),
  removeRecentDir: (dir) =>
    hasTauri ? invoke('remove_recent_dir', { dir }) : Promise.resolve({ ok: true }),
  saveCrawlHistory: (entry) =>
    hasTauri ? invoke('save_crawl_history', { entry }) : Promise.resolve({ ok: true }),
  saveDownloaderConfig: (config) =>
    hasTauri ? invoke('save_downloader_config', { config }) : Promise.resolve({ ok: true }),
  saveDesktopPrefs: (prefs) =>
    hasTauri ? invoke('save_desktop_prefs', prefs) : Promise.resolve({ ok: true }),
  testDownloader: (config) =>
    hasTauri ? invoke('test_downloader_cmd', { config }) : Promise.resolve({ ok: false, error: '仅桌面端支持测试下载器' }),
  pushToDownloader: (payload) =>
    hasTauri ? invoke('push_to_downloader', payload) : Promise.resolve({ ok: false, error: '仅桌面端支持推送下载器' }),
  loadResults: async (targetPath) => {
    if (!hasTauri) {
      return { ok: false, error: '请在桌面端打开本地片库文件夹', outputDir: targetPath || '', total: 0, items: [] };
    }
    const result = await invoke('load_results', { targetPath });
    if (result?.items) {
      result.items = result.items.map((item) => ({
        ...item,
        imageUrl: item.imagePath ? convertFileSrc(item.imagePath) : null,
      }));
    }
    return result;
  },
  copyText: async (text) => {
    if (hasTauri) return invoke('copy_text', { text });
    try {
      await navigator.clipboard.writeText(text);
      return { ok: true };
    } catch (error) {
      return { ok: false, error: String(error) };
    }
  },
  saveFileDialog: (defaultName) =>
    hasTauri ? invoke('save_file_dialog', { defaultName }) : Promise.resolve({ ok: false, canceled: true }),
  writeFile: (filePath, content) =>
    hasTauri ? invoke('write_file', { filePath, content }) : Promise.resolve({ ok: false, error: '仅桌面端支持保存文件' }),
  loadSavedDirs: () => (hasTauri ? invoke('load_saved_dirs') : Promise.resolve({})),
  saveSavedDirs: (dirs) => (hasTauri ? invoke('save_saved_dirs', dirs) : Promise.resolve({ ok: true })),
  getEnvStatus: () => (hasTauri ? invoke('get_env_status') : Promise.resolve(null)),
  onProcessEvent: (callback) => {
    if (!hasTauri) return () => {};
    let unlisten = () => {};
    listen('process-event', (event) => callback(event.payload)).then((fn) => {
      unlisten = fn;
    });
    return () => unlisten();
  },
};

/* ═══ Hydrate Static Vector Icons ═══ */
hydrateIcons();
document.getElementById('emptyArt').innerHTML = ICONS.emptyArt;

/* ═══ DOM References ═══ */
const views = {
  library: document.getElementById('view-library'),
  crawler: document.getElementById('view-crawler'),
};
const navTabs = document.querySelectorAll('.nav-tab[data-view]');
const brandHome = document.getElementById('brandHome');
const navLibraryCount = document.getElementById('navLibraryCount');

const statusPillBtn = document.getElementById('statusPillBtn');
const runDot = document.getElementById('runDot');
const runState = document.getElementById('runState');
const statusSub = document.getElementById('statusSub');
const navErrorBadge = document.getElementById('navErrorBadge');
const topStopBtn = document.getElementById('topStopBtn');
const downloaderBtn = document.getElementById('downloaderBtn');
const downloaderReadyDot = document.getElementById('downloaderReadyDot');
const themeToggleBtn = document.getElementById('themeToggleBtn');
const themeIcon = document.getElementById('themeIcon');

/* Library Bar & Gallery */
const resultSearchInput = document.getElementById('resultSearch');
const searchKbd = document.getElementById('searchKbd');
const clearSearchBtn = document.getElementById('clearSearchBtn');
const recentDirsBtn = document.getElementById('recentDirsBtn');
const recentDirsMenu = document.getElementById('recentDirsMenu');
const resultDirName = document.getElementById('resultDirName');
const resultDirInput = document.getElementById('resultDir');
const chooseResultDirButton = document.getElementById('chooseResultDir');
const loadResultsButton = document.getElementById('loadResults');
const openResultDirButton = document.getElementById('openResultDir');
const sortSelect = document.getElementById('sortSelect');
const densityButtons = document.querySelectorAll('.vs-btn[data-density]');
const repairPostersBtn = document.getElementById('repairPostersBtn');
const missingPosterCount = document.getElementById('missingPosterCount');
const toggleSelectModeBtn = document.getElementById('toggleSelectModeBtn');
const exportMagnetsButton = document.getElementById('exportMagnets');

const heroSpotlight = document.getElementById('heroSpotlight');
const heroBackdrop = document.getElementById('heroBackdrop');
const heroCode = document.getElementById('heroCode');
const heroTitle = document.getElementById('heroTitle');
const heroTags = document.getElementById('heroTags');
const heroPoster = document.getElementById('heroPoster');
const heroPosterFrame = document.getElementById('heroPosterFrame');
const heroOpenDetail = document.getElementById('heroOpenDetail');
const heroCopyMagnet = document.getElementById('heroCopyMagnet');
const heroOpenMagnet = document.getElementById('heroOpenMagnet');
const heroPrevBtn = document.getElementById('heroPrevBtn');
const heroNextBtn = document.getElementById('heroNextBtn');

const searchMatches = document.getElementById('searchMatches');
const personBanner = document.getElementById('personBanner');
const personAvatar = document.getElementById('personAvatar');
const personName = document.getElementById('personName');
const personStats = document.getElementById('personStats');
const personCrawlMore = document.getElementById('personCrawlMore');
const personExportBtn = document.getElementById('personExportBtn');
const personClearBtn = document.getElementById('personClearBtn');

const filterBar = document.getElementById('filterBar');
const facetTabs = document.querySelectorAll('.facet-tab[data-facet]');
const scopeButtons = document.querySelectorAll('.scope-chip[data-scope]');
const scopeAllCount = document.getElementById('scopeAllCount');
const scopeMagnetCount = document.getElementById('scopeMagnetCount');
const scopeEmptyCount = document.getElementById('scopeEmptyCount');
const scopeFavCount = document.getElementById('scopeFavCount');
const scopeWatchedCount = document.getElementById('scopeWatchedCount');
const resultStats = document.getElementById('resultStats');
const resultCount = document.getElementById('resultCount');
const magnetCount = document.getElementById('magnetCount');
const resetFiltersBtn = document.getElementById('resetFiltersBtn');
const actressFilterContainer = document.getElementById('actressFilter');

const emptyState = document.getElementById('emptyState');
const emptyTitle = document.getElementById('emptyTitle');
const resultsMessage = document.getElementById('resultsMessage');
const emptyChooseDir = document.getElementById('emptyChooseDir');
const emptyGoCrawler = document.getElementById('emptyGoCrawler');
const resultsList = document.getElementById('resultsList');
const galleryLoadMore = document.getElementById('galleryLoadMore');
const loadMoreCardsBtn = document.getElementById('loadMoreCardsBtn');
const batchActionBar = document.getElementById('batchActionBar');
const batchSelectedCount = document.getElementById('batchSelectedCount');
const batchSelectAllBtn = document.getElementById('batchSelectAllBtn');
const batchClearSelBtn = document.getElementById('batchClearSelBtn');
const batchCopyBtn = document.getElementById('batchCopyBtn');
const batchExportBtn = document.getElementById('batchExportBtn');
const batchPushBtn = document.getElementById('batchPushBtn');
const batchDeleteBtn = document.getElementById('batchDeleteBtn');
const batchExitBtn = document.getElementById('batchExitBtn');
const libraryScroll = document.getElementById('libraryScroll');
const libraryCrawlRibbon = document.getElementById('libraryCrawlRibbon');
const ribbonHeadline = document.getElementById('ribbonHeadline');
const ribbonMeta = document.getElementById('ribbonMeta');
const ribbonProgressBar = document.getElementById('ribbonProgressBar');
const ribbonOpenLog = document.getElementById('ribbonOpenLog');
const ribbonStopBtn = document.getElementById('ribbonStopBtn');

/* Foolproof Grabber View */
const form = document.getElementById('crawlForm');
const envProxyDot = document.getElementById('envProxyDot');
const envProxyText = document.getElementById('envProxyText');
const envMirrorDot = document.getElementById('envMirrorDot');
const envMirrorText = document.getElementById('envMirrorText');
const envBrowserDot = document.getElementById('envBrowserDot');
const envBrowserText = document.getElementById('envBrowserText');
const crawlHistoryStrip = document.getElementById('crawlHistoryStrip');
const crawlHistoryList = document.getElementById('crawlHistoryList');
const zoneButtons = document.querySelectorAll('.zone-btn[data-zone]');
const step1Label = document.getElementById('step1Label');
const inputModeButtons = document.querySelectorAll('.input-mode-btn[data-input-mode]');
const searchModePane = document.getElementById('searchModePane');
const batchCodesPane = document.getElementById('batchCodesPane');
const batchCodesInput = document.getElementById('batchCodes');
const batchCodesMeta = document.getElementById('batchCodesMeta');
const clearBatchCodesBtn = document.getElementById('clearBatchCodes');
const qtyStep = document.getElementById('qtyStep');
const limitInput = document.getElementById('limit');
const qtyPills = document.querySelectorAll('.qty-pill[data-qty]');
const modeCards = document.querySelectorAll('.mode-card[data-mode]');
const crawlSortButtons = document.querySelectorAll('.crawl-sort-btn[data-crawl-sort]');
const outputInput = document.getElementById('output');
const chooseOutputButton = document.getElementById('chooseOutput');
const openOutputButton = document.getElementById('openOutput');
const startCrawlButton = document.getElementById('startCrawl');
const stopTaskButton = document.getElementById('stopTask');
const startUpdateButton = document.getElementById('startUpdate');
const liveFeedback = document.getElementById('liveFeedback');
const liveHeadline = document.getElementById('liveHeadline');
const progressLabel = document.getElementById('progressLabel');
const progressBar = document.getElementById('progressBar');
const metricSaved = document.getElementById('metricSaved');
const metricSkipped = document.getElementById('metricSkipped');
const metricFailed = document.getElementById('metricFailed');
const metricEtaWrap = document.getElementById('metricEtaWrap');
const metricEta = document.getElementById('metricEta');
const liveStatsText = document.getElementById('liveStatsText');
const watchInLibraryBtn = document.getElementById('watchInLibraryBtn');
const openLogFromFeedback = document.getElementById('openLogFromFeedback');
const commandPreview = document.getElementById('commandPreview');
const copyCommandBtn = document.getElementById('copyCommandBtn');
const closeToTrayInput = document.getElementById('closeToTray');
const notifyOnCompleteInput = document.getElementById('notifyOnComplete');

/* Slide-Over Log Drawer */
const logDrawerWrap = document.getElementById('logDrawerWrap');
const logBackdrop = document.getElementById('logBackdrop');
const closeLogDrawerBtn = document.getElementById('closeLogDrawer');
const sheetStatusText = document.getElementById('sheetStatusText');
const logFilterButtons = document.querySelectorAll('.log-filter');
const copyAllLogsBtn = document.getElementById('copyAllLogs');
const clearLogButton = document.getElementById('clearLog');
const logOutput = document.getElementById('logOutput');

/* Theater Detail Modal & Lightbox */
const detailModal = document.getElementById('detailModal');
const modalBackdrop = document.getElementById('modalBackdrop');
const closeDetailModalButton = document.getElementById('closeDetailModal');
const detailAmbient = document.getElementById('detailAmbient');
const detailPrevBtn = document.getElementById('detailPrevBtn');
const detailNextBtn = document.getElementById('detailNextBtn');
const detailIndexLabel = document.getElementById('detailIndexLabel');
const detailPoster = document.getElementById('detailPoster');
const detailTags = document.getElementById('detailTags');
const detailTitle = document.getElementById('detailTitle');
const detailMeta = document.getElementById('detailMeta');
const detailMagnetCount = document.getElementById('detailMagnetCount');
const detailMagnetList = document.getElementById('detailMagnetList');
const copyDetailFirstButton = document.getElementById('copyDetailFirst');
const pushDetailFirstButton = document.getElementById('pushDetailFirst');
const copyDetailAllButton = document.getElementById('copyDetailAll');
const openDetailFirstButton = document.getElementById('openDetailFirst');
const detailFavBtn = document.getElementById('detailFavBtn');
const detailFavIcon = document.getElementById('detailFavIcon');
const detailFavText = document.getElementById('detailFavText');
const detailWatchedBtn = document.getElementById('detailWatchedBtn');
const detailWatchedText = document.getElementById('detailWatchedText');
const detailDeleteBtn = document.getElementById('detailDeleteBtn');

/* Downloader Settings Modal */
const downloaderModal = document.getElementById('downloaderModal');
const downloaderBackdrop = document.getElementById('downloaderBackdrop');
const closeDownloaderModalBtn = document.getElementById('closeDownloaderModal');
const cancelDownloaderBtn = document.getElementById('cancelDownloaderBtn');
const saveDownloaderBtn = document.getElementById('saveDownloaderBtn');
const testDownloaderBtn = document.getElementById('testDownloaderBtn');
const dlKindButtons = document.querySelectorAll('[data-dl-kind]');
const dlUrlInput = document.getElementById('dlUrl');
const dlUsernameInput = document.getElementById('dlUsername');
const dlPasswordInput = document.getElementById('dlPassword');
const dlTokenInput = document.getElementById('dlToken');
const dlSavePathInput = document.getElementById('dlSavePath');
const dlCategoryInput = document.getElementById('dlCategory');
const dlQbAuthRow = document.getElementById('dlQbAuthRow');
const dlAriaTokenRow = document.getElementById('dlAriaTokenRow');
const dlCategoryField = document.getElementById('dlCategoryField');
const dlTestStatus = document.getElementById('dlTestStatus');

/* Delete Confirmation Modal */
const deleteConfirmModal = document.getElementById('deleteConfirmModal');
const deleteConfirmBackdrop = document.getElementById('deleteConfirmBackdrop');
const closeDeleteModalBtn = document.getElementById('closeDeleteModal');
const cancelDeleteBtn = document.getElementById('cancelDeleteBtn');
const confirmDeleteBtn = document.getElementById('confirmDeleteBtn');
const deleteConfirmTitle = document.getElementById('deleteConfirmTitle');
const deleteConfirmDesc = document.getElementById('deleteConfirmDesc');
const deletePostersCheckbox = document.getElementById('deletePostersCheckbox');

const posterLightbox = document.getElementById('posterLightbox');
const lightboxImg = document.getElementById('lightboxImg');
const closeLightboxBtn = document.getElementById('closeLightbox');
const toastContainer = document.getElementById('toastContainer');

/* ═══ App State ═══ */
const STORAGE_KEY_OUTPUT = 'jav-gui-output-dir';
const STORAGE_KEY_RESULT_DIR = 'jav-gui-result-dir';
const STORAGE_KEY_DENSITY = 'jav-studio-density';
const STORAGE_KEY_THEME = 'jav-studio-theme';

let activeTheme = localStorage.getItem(STORAGE_KEY_THEME) || 'dark';
let activeDensity = localStorage.getItem(STORAGE_KEY_DENSITY) || 'large';
let resultItems = [];
let currentFiltered = [];
let heroItem = null;
let heroPool = [];
let heroIndex = 0;
let activeScope = 'all';
let activeFacet = 'actress';
let activeActressFilter = null;
let activePrefixFilter = null;
let activeCategoryFilter = null;
let activeSort = 'default';
let activeCrawlSort = 'latest';
let activeInputMode = 'search';
let activeUncensored = false;
let activeDetailIndex = -1;
let activeDetailItem = null;

let recentDirs = [];
let crawlHistory = [];
let downloaderConfig = {
  kind: 'qbittorrent',
  url: '',
  username: '',
  password: '',
  token: '',
  savePath: '',
  category: '',
};
let isSelectMode = false;
const selectedTitles = new Set();
let pendingDeleteTitles = [];
let renderedCount = 0;
const RENDER_BATCH_SIZE = 48;
let lazyObserver = null;

let logEntries = [];
let activeLogFilter = 'all';
let isJobRunning = false;
let currentJobKind = null;
let currentRunLabel = '空闲';
let activeCrawlOutputDir = '';
let liveRefreshTimer = null;
let loadResultsSeq = 0;
const recentSavedCodes = new Set();
let stats = {
  target: 0,
  success: 0,
  skipped: 0,
  failed: 0,
  errors: 0,
  etaSecs: null,
  page: 1,
  phase: 'idle',
  hasStructuredProgress: false,
};

const optionMap = [
  ['parallel', '--parallel'],
  ['delay', '--delay'],
  ['proxy', '--proxy'],
  ['base', '--base'],
  ['output', '--output'],
  ['cookies', '--cookies'],
];

const flagMap = [
  ['skipExisting', '--skip-existing'],
  ['subOnly', '--sub-only'],
  ['cloudflare', '--cloudflare'],
  ['nomag', '--nomag'],
  ['allmag', '--allmag'],
  ['nopic', '--nopic'],
  ['debug', '--debug'],
  ['noStrictSsl', '--no-strict-ssl'],
];

/* ═══ Helpers ═══ */
function getValue(id) {
  return document.getElementById(id).value.trim();
}
function getChecked(id) {
  return document.getElementById(id).checked;
}
function basenameOf(pathStr) {
  const cleaned = String(pathStr || '').trim().replace(/[\\/]+$/, '');
  if (!cleaned) return '未选片库';
  const parts = cleaned.split(/[\\/]/);
  return parts[parts.length - 1] || cleaned;
}
function parseSizeToMb(label) {
  const text = String(label || '').trim().toUpperCase();
  const num = parseFloat(text);
  if (!Number.isFinite(num)) return 0;
  if (text.includes('GB')) return num * 1024;
  if (text.includes('TB')) return num * 1024 * 1024;
  return num;
}
function largestMagnet(item) {
  const list = item?.magnetLinks || [];
  if (list.length === 0) return null;
  return list.reduce((best, cur) => (parseSizeToMb(cur.size) > parseSizeToMb(best.size) ? cur : best), list[0]);
}
function quoteArg(arg) {
  if (!/\s/.test(arg)) return arg;
  return `"${arg.replace(/"/g, '\\"')}"`;
}
function parseBatchCodes(raw) {
  const seen = new Set();
  const out = [];
  for (const token of String(raw || '').split(/[\s,;，；、|]+/)) {
    const cleaned = token.trim().replace(/^["'[\]()]+|["'[\]()]+$/g, '');
    if (!cleaned) continue;
    const upper = cleaned.toUpperCase();
    if (!seen.has(upper)) {
      seen.add(upper);
      out.push(upper);
    }
  }
  return out;
}
function formatEta(secs) {
  if (secs == null || !Number.isFinite(secs)) return '';
  if (secs <= 0) return '即将完成';
  if (secs < 60) return `约 ${secs} 秒`;
  const mins = Math.floor(secs / 60);
  const rem = secs % 60;
  return rem > 0 ? `约 ${mins} 分 ${rem} 秒` : `约 ${mins} 分钟`;
}
function normalizeDirPath(p) {
  return String(p || '').trim().replace(/[\\/]+$/, '');
}

function showToast(message, type = 'info') {
  const toast = document.createElement('div');
  toast.className = `toast ${type}`;
  const icon = document.createElement('span');
  icon.className = 'toast-icon';
  icon.innerHTML =
    type === 'success' ? ICONS.check : type === 'error' || type === 'warn' ? ICONS.alert : ICONS.sparkles;
  const text = document.createElement('span');
  text.textContent = message;
  toast.append(icon, text);
  toastContainer.appendChild(toast);
  setTimeout(() => {
    toast.classList.add('leaving');
    setTimeout(() => toast.remove(), 220);
  }, 2400);
}

/* ═══ Theme & View Switching ═══ */
function applyTheme(theme) {
  activeTheme = theme === 'light' ? 'light' : 'dark';
  document.documentElement.setAttribute('data-theme', activeTheme);
  localStorage.setItem(STORAGE_KEY_THEME, activeTheme);
  themeIcon.innerHTML = activeTheme === 'dark' ? ICONS.sun : ICONS.moon;
}

themeToggleBtn.addEventListener('click', () => {
  applyTheme(activeTheme === 'dark' ? 'light' : 'dark');
});

function switchView(name) {
  if (!views[name]) return;
  Object.entries(views).forEach(([key, section]) => {
    const active = key === name;
    section.hidden = !active;
    section.classList.toggle('active', active);
  });
  navTabs.forEach((btn) => btn.classList.toggle('active', btn.dataset.view === name));
}

navTabs.forEach((btn) => btn.addEventListener('click', () => switchView(btn.dataset.view)));
brandHome.addEventListener('click', () => switchView('library'));
emptyGoCrawler.addEventListener('click', () => switchView('crawler'));

/* Log Slide-Over Drawer */
function openLogDrawer() {
  logDrawerWrap.classList.add('open');
  logDrawerWrap.setAttribute('aria-hidden', 'false');
}
function closeLogDrawer() {
  logDrawerWrap.classList.remove('open');
  logDrawerWrap.setAttribute('aria-hidden', 'true');
}
statusPillBtn.addEventListener('click', openLogDrawer);
openLogFromFeedback.addEventListener('click', openLogDrawer);
ribbonOpenLog.addEventListener('click', openLogDrawer);
closeLogDrawerBtn.addEventListener('click', closeLogDrawer);
logBackdrop.addEventListener('click', closeLogDrawer);

/* ═══ Input Mode Switch (Search / Actress vs Batch Codes) ═══ */
function setInputMode(mode) {
  activeInputMode = mode === 'codes' ? 'codes' : 'search';
  inputModeButtons.forEach((btn) =>
    btn.classList.toggle('active', btn.dataset.inputMode === activeInputMode),
  );
  const isCodes = activeInputMode === 'codes';
  searchModePane.hidden = isCodes;
  batchCodesPane.hidden = !isCodes;
  qtyStep.classList.toggle('is-muted', isCodes);
  step1Label.innerHTML = isCodes
    ? '粘贴番号清单<span>（批量直达抓取，自动去重）</span>'
    : '想抓什么？<span>（输入演员名自动匹配专属主页；留空抓最新）</span>';
  updateBatchCodesMeta();
  updatePreview();
}

function updateBatchCodesMeta() {
  const codes = parseBatchCodes(batchCodesInput.value);
  batchCodesMeta.innerHTML = `已识别 <strong>${codes.length}</strong> 个番号 · 优先直达详情页，未命中自动搜索`;
}

inputModeButtons.forEach((btn) => {
  btn.addEventListener('click', () => setInputMode(btn.dataset.inputMode));
});
batchCodesInput.addEventListener('input', () => {
  updateBatchCodesMeta();
  updatePreview();
});
clearBatchCodesBtn.addEventListener('click', () => {
  batchCodesInput.value = '';
  updateBatchCodesMeta();
  updatePreview();
  batchCodesInput.focus();
});

/* ═══ Quantity Pill Sync ═══ */
function syncQtyPills() {
  const val = String(limitInput.value).trim();
  qtyPills.forEach((pill) => {
    pill.classList.toggle('active', pill.dataset.qty === val);
  });
}

qtyPills.forEach((pill) => {
  pill.addEventListener('click', () => {
    limitInput.value = pill.dataset.qty;
    syncQtyPills();
    updatePreview();
  });
});
limitInput.addEventListener('input', () => {
  syncQtyPills();
  updatePreview();
});

/* ═══ Built-in Smart Speed Modes ═══ */
const SPEED_MODES = {
  balanced: { parallel: '2', delay: '2', timeout: '30', label: '平衡推荐' },
  turbo: { parallel: '4', delay: '1', timeout: '25', label: '极速批量' },
  safe: { parallel: '1', delay: '3.5', timeout: '40', label: '防封稳抓' },
};

function syncModeCards() {
  const p = getValue('parallel');
  const d = getValue('delay');
  modeCards.forEach((card) => {
    const cfg = SPEED_MODES[card.dataset.mode];
    card.classList.toggle('active', Boolean(cfg && cfg.parallel === p && cfg.delay === d));
  });
}

modeCards.forEach((card) => {
  card.addEventListener('click', () => {
    const cfg = SPEED_MODES[card.dataset.mode];
    if (!cfg) return;
    document.getElementById('parallel').value = cfg.parallel;
    document.getElementById('delay').value = cfg.delay;
    document.getElementById('timeout').value = cfg.timeout;
    syncModeCards();
    updatePreview();
    showToast(`已切换为「${cfg.label}」模式`, 'info');
  });
});

/* ═══ Smart Environment Detection ═══ */
async function refreshEnvStatus() {
  const env = await window.javLauncher.getEnvStatus().catch(() => null);
  if (!env) {
    envProxyDot.className = 'env-dot ok';
    envProxyText.textContent = '桌面端自动接管系统代理';
    envMirrorDot.className = 'env-dot ok';
    envMirrorText.textContent = '支持一键更新防屏蔽地址';
    envBrowserDot.className = 'env-dot';
    envBrowserText.textContent = '按需自动检测 Chrome';
    return;
  }

  const manualProxy = getValue('proxy');
  if (manualProxy) {
    envProxyDot.className = 'env-dot ok';
    envProxyText.textContent = `手动代理: ${manualProxy}`;
  } else if (env.systemProxy) {
    envProxyDot.className = 'env-dot ok';
    envProxyText.textContent = `已接管系统代理 (${env.systemProxy})`;
  } else {
    envProxyDot.className = 'env-dot warn';
    envProxyText.textContent = '直连模式（可在高级设置填代理）';
  }

  if (env.antiblockCount > 0) {
    envMirrorDot.className = 'env-dot ok';
    envMirrorText.textContent = `已就绪 · ${env.antiblockCount} 个可用镜像`;
  } else {
    envMirrorDot.className = 'env-dot warn';
    envMirrorText.textContent = '默认主站（可点更新镜像）';
  }

  if (env.browserAvailable) {
    envBrowserDot.className = 'env-dot ok';
    envBrowserText.textContent = '已检测到本机 Chrome/Chromium';
  } else {
    envBrowserDot.className = 'env-dot';
    envBrowserText.textContent = '未检测到 Chrome（普通抓取不需要）';
  }
}

/* ═══ Directory Persistence ═══ */
function updateDirLabels() {
  const dir = resultDirInput.value.trim() || outputInput.value.trim();
  resultDirName.textContent = dir ? basenameOf(dir) : '未选片库';
  resultDirName.title = dir || '点击右侧选择片库目录';
}

function persistDirs({ outputDir, resultDir }) {
  if (typeof outputDir === 'string') {
    localStorage.setItem(STORAGE_KEY_OUTPUT, outputDir);
    pushLocalRecentDir(outputDir);
  }
  if (typeof resultDir === 'string') {
    localStorage.setItem(STORAGE_KEY_RESULT_DIR, resultDir);
    pushLocalRecentDir(resultDir);
  }
  updateDirLabels();
  renderRecentDirsMenu();
  window.javLauncher
    .saveSavedDirs({
      outputDir: typeof outputDir === 'string' ? outputDir : null,
      resultDir: typeof resultDir === 'string' ? resultDir : null,
    })
    .catch(() => {});
}

function pushLocalRecentDir(dir) {
  const cleaned = normalizeDirPath(dir);
  if (!cleaned) return;
  recentDirs = [cleaned, ...recentDirs.filter((item) => normalizeDirPath(item) !== cleaned)].slice(0, 10);
}

function isDownloaderConfigured() {
  return Boolean(downloaderConfig?.url && downloaderConfig.url.trim().length > 0);
}

function syncDownloaderIndicator() {
  const configured = isDownloaderConfigured();
  downloaderReadyDot.hidden = !configured;
  downloaderBtn.title = configured
    ? `下载器已配置 (${downloaderConfig.kind === 'aria2' ? 'Aria2' : 'qBittorrent'}) · 点击修改`
    : '配置下载器一键推送 (qBittorrent / Aria2)';
}

function renderRecentDirsMenu() {
  recentDirsMenu.innerHTML = '';
  const title = document.createElement('div');
  title.className = 'recent-dirs-title';
  title.textContent = '最近打开的片库';
  recentDirsMenu.appendChild(title);

  if (recentDirs.length === 0) {
    const empty = document.createElement('div');
    empty.className = 'recent-dir-empty';
    empty.textContent = '暂无历史目录，点右侧「换目录」添加';
    recentDirsMenu.appendChild(empty);
    return;
  }

  const currentDir = normalizeDirPath(resultDirInput.value || outputInput.value);
  recentDirs.forEach((dir) => {
    const row = document.createElement('div');
    row.className = `recent-dir-item${normalizeDirPath(dir) === currentDir ? ' active' : ''}`;
    row.role = 'button';
    row.tabIndex = 0;

    const info = document.createElement('div');
    info.className = 'recent-dir-info';
    const name = document.createElement('strong');
    name.textContent = basenameOf(dir);
    const full = document.createElement('span');
    full.textContent = dir;
    full.title = dir;
    info.append(name, full);

    const del = document.createElement('button');
    del.type = 'button';
    del.className = 'recent-dir-remove';
    del.title = '从列表中移除';
    del.innerHTML = ICONS.close;
    del.addEventListener('click', async (event) => {
      event.stopPropagation();
      recentDirs = recentDirs.filter((item) => normalizeDirPath(item) !== normalizeDirPath(dir));
      renderRecentDirsMenu();
      await window.javLauncher.removeRecentDir(dir);
    });

    row.append(info, del);
    row.addEventListener('click', async () => {
      recentDirsMenu.hidden = true;
      resultDirInput.value = dir;
      persistDirs({ resultDir: dir });
      await loadResults();
    });
    recentDirsMenu.appendChild(row);
  });
}

recentDirsBtn.addEventListener('click', (event) => {
  event.stopPropagation();
  renderRecentDirsMenu();
  recentDirsMenu.hidden = !recentDirsMenu.hidden;
});
document.addEventListener('click', (event) => {
  if (!recentDirsMenu.hidden && !recentDirsMenu.contains(event.target) && !recentDirsBtn.contains(event.target)) {
    recentDirsMenu.hidden = true;
  }
});

function renderCrawlHistory() {
  crawlHistoryList.innerHTML = '';
  if (!Array.isArray(crawlHistory) || crawlHistory.length === 0) {
    crawlHistoryStrip.hidden = true;
    return;
  }
  crawlHistoryStrip.hidden = false;
  crawlHistory.slice(0, 8).forEach((entry) => {
    const chip = document.createElement('button');
    chip.type = 'button';
    chip.className = 'history-chip';
    chip.textContent = entry.label || entry.search || '最新抓取';
    chip.title = `${entry.timestamp || ''} · 点击一键填入此任务配置`;
    chip.addEventListener('click', () => {
      if (entry.inputMode === 'codes') {
        setInputMode('codes');
        batchCodesInput.value = entry.codes || '';
        updateBatchCodesMeta();
      } else {
        setInputMode('search');
        document.getElementById('search').value = entry.search || '';
        if (entry.limit != null && entry.limit !== '') {
          limitInput.value = entry.limit;
          syncQtyPills();
        }
        activeCrawlSort = entry.sort === 'hot' ? 'hot' : 'latest';
        crawlSortButtons.forEach((b) => b.classList.toggle('active', b.dataset.crawlSort === activeCrawlSort));
      }
      setUncensoredMode(Boolean(entry.uncensored));
      document.getElementById('subOnly').checked = Boolean(entry.subOnly);
      if (entry.output) {
        outputInput.value = entry.output;
      }
      updatePreview();
      showToast(`已填入历史任务：${chip.textContent}`, 'info');
    });
    crawlHistoryList.appendChild(chip);
  });
}

function setUncensoredMode(uncensored) {
  activeUncensored = Boolean(uncensored);
  zoneButtons.forEach((btn) =>
    btn.classList.toggle('active', (btn.dataset.zone === 'uncensored') === activeUncensored),
  );
  updatePreview();
}

zoneButtons.forEach((btn) => {
  btn.addEventListener('click', () => {
    setUncensoredMode(btn.dataset.zone === 'uncensored');
    showToast(activeUncensored ? '已切换至「无码区」抓取' : '已切换至「有码主站」抓取', 'info');
  });
});

(async function bootstrap() {
  applyTheme(activeTheme);
  applyDensity(activeDensity);
  syncQtyPills();

  const localOutput = localStorage.getItem(STORAGE_KEY_OUTPUT) || '';
  const localResultDir = localStorage.getItem(STORAGE_KEY_RESULT_DIR) || '';
  if (localOutput) outputInput.value = localOutput;
  if (localResultDir) resultDirInput.value = localResultDir;

  try {
    const saved = await window.javLauncher.loadSavedDirs();
    if (saved?.[STORAGE_KEY_OUTPUT]) {
      outputInput.value = saved[STORAGE_KEY_OUTPUT];
      localStorage.setItem(STORAGE_KEY_OUTPUT, saved[STORAGE_KEY_OUTPUT]);
    }
    if (saved?.[STORAGE_KEY_RESULT_DIR]) {
      resultDirInput.value = saved[STORAGE_KEY_RESULT_DIR];
      localStorage.setItem(STORAGE_KEY_RESULT_DIR, saved[STORAGE_KEY_RESULT_DIR]);
    }
    if (Array.isArray(saved?.recentDirs)) {
      recentDirs = saved.recentDirs;
    }
    if (Array.isArray(saved?.crawlHistory)) {
      crawlHistory = saved.crawlHistory;
    }
    if (saved?.downloader && typeof saved.downloader === 'object') {
      downloaderConfig = { ...downloaderConfig, ...saved.downloader };
    }
    if (typeof saved?.closeToTray === 'boolean') {
      closeToTrayInput.checked = saved.closeToTray;
    }
    if (typeof saved?.notifyOnComplete === 'boolean') {
      notifyOnCompleteInput.checked = saved.notifyOnComplete;
    }
  } catch {
    // Fallback to localStorage outside Tauri.
  }

  updateDirLabels();
  renderRecentDirsMenu();
  renderCrawlHistory();
  syncDownloaderIndicator();
  updatePreview();
  syncModeCards();
  renderLogs();
  refreshEnvStatus();

  if (hasTauri && (resultDirInput.value.trim() || outputInput.value.trim())) {
    loadResults({ silent: true });
  }
})();

/* ═══ Command Builder & Preview ═══ */
function buildArgs() {
  const args = [];
  if (activeInputMode === 'codes') {
    const codes = parseBatchCodes(batchCodesInput.value);
    if (codes.length > 0) {
      args.push('--codes', codes.join(','));
    }
  } else {
    const search = getValue('search');
    if (search) args.push('--search', search);
    const limit = getValue('limit');
    if (limit) args.push('--limit', limit);
    if (activeCrawlSort === 'hot') {
      args.push('--sort', 'hot');
    }
    if (activeUncensored) {
      args.push('--uncensored');
    }
    const startPage = Number(getValue('startPage'));
    if (Number.isFinite(startPage) && startPage > 1) {
      args.push('--start-page', String(Math.floor(startPage)));
    }
  }
  for (const [id, flag] of optionMap) {
    const value = getValue(id);
    if (value) args.push(flag, value);
  }
  const timeoutSeconds = Number(getValue('timeout'));
  if (Number.isFinite(timeoutSeconds) && timeoutSeconds > 0) {
    args.push('--timeout', String(Math.round(timeoutSeconds * 1000)));
  }
  for (const [id, flag] of flagMap) {
    if (id === 'subOnly' && activeInputMode === 'codes') continue;
    if (getChecked(id)) args.push(flag);
  }
  return args;
}

crawlSortButtons.forEach((btn) => {
  btn.addEventListener('click', () => {
    activeCrawlSort = btn.dataset.crawlSort === 'hot' ? 'hot' : 'latest';
    crawlSortButtons.forEach((item) => item.classList.toggle('active', item === btn));
    updatePreview();
    if (activeCrawlSort === 'hot') {
      showToast('已启用「按热度优先」，将优先抓取字幕/高清热门作品', 'info');
    }
  });
});

function updatePreview() {
  const args = buildArgs();
  commandPreview.value = ['jav', 'crawl', ...args].map(quoteArg).join(' ');
  updateDirLabels();
}

form.addEventListener('input', () => {
  syncModeCards();
  updatePreview();
});
form.addEventListener('change', () => {
  syncModeCards();
  updatePreview();
  refreshEnvStatus();
});
outputInput.addEventListener('change', () => persistDirs({ outputDir: outputInput.value.trim() }));
closeToTrayInput.addEventListener('change', () => {
  window.javLauncher
    .saveDesktopPrefs({ closeToTray: closeToTrayInput.checked, notifyOnComplete: null })
    .catch(() => {});
});
notifyOnCompleteInput.addEventListener('change', () => {
  window.javLauncher
    .saveDesktopPrefs({ closeToTray: null, notifyOnComplete: notifyOnCompleteInput.checked })
    .catch(() => {});
});
copyCommandBtn.addEventListener('click', () => copyText(commandPreview.value, '已复制命令'));

/* ═══ Job Lifecycle ═══ */
function setRunning(running, label, jobKind = currentJobKind) {
  isJobRunning = running;
  currentJobKind = running ? jobKind : null;
  currentRunLabel = label;
  runState.textContent = label;
  runDot.className = `status-dot ${running ? 'running' : 'idle'}`;
  statusPillBtn.classList.toggle('is-running', running);
  topStopBtn.hidden = !running;
  startCrawlButton.hidden = running;
  stopTaskButton.hidden = !running;
  startCrawlButton.disabled = running;
  startUpdateButton.disabled = running;
  repairPostersBtn.disabled = running;
  stopTaskButton.disabled = !running;
  if (running) {
    liveFeedback.hidden = false;
  }
  libraryCrawlRibbon.hidden = !(running && (currentJobKind === 'crawl' || currentJobKind === 'repair'));
  updateSheetSubtitle();
  updateDashboard();
}

function scheduleLiveLibraryRefresh() {
  if (!hasTauri) return;
  const crawlDir = normalizeDirPath(activeCrawlOutputDir);
  const currentLibDir = normalizeDirPath(resultDirInput.value);
  if (crawlDir && currentLibDir && crawlDir !== currentLibDir) {
    return;
  }
  if (crawlDir && !currentLibDir) {
    resultDirInput.value = crawlDir;
    persistDirs({ resultDir: crawlDir });
  }
  if (liveRefreshTimer) return;
  liveRefreshTimer = setTimeout(async () => {
    liveRefreshTimer = null;
    await loadResults({ silent: true, preserveState: true });
  }, 1100);
}

watchInLibraryBtn.addEventListener('click', async () => {
  const dir = activeCrawlOutputDir || getValue('output');
  if (dir) {
    resultDirInput.value = dir;
    persistDirs({ resultDir: dir });
  }
  switchView('library');
  await loadResults({ silent: true, preserveState: true });
});

async function runAction(action, args = []) {
  const result =
    action === 'crawl'
      ? await window.javLauncher.startCrawl(args)
      : await window.javLauncher.startUpdate();

  if (!result.ok) {
    const msg = result.error || '启动失败';
    appendLog('error', msg, new Date().toLocaleTimeString());
    showToast(msg, 'error');
    if (!result.alreadyRunning) {
      setRunning(false, '空闲');
      liveHeadline.textContent = msg;
    }
  }
}

startCrawlButton.addEventListener('click', async () => {
  if (activeInputMode === 'codes') {
    const codes = parseBatchCodes(batchCodesInput.value);
    if (codes.length === 0) {
      showToast('请先在批量清单里粘贴至少 1 个番号', 'warn');
      batchCodesInput.focus();
      return;
    }
  }
  const args = buildArgs();
  const initialTarget =
    activeInputMode === 'codes'
      ? parseBatchCodes(batchCodesInput.value).length
      : Number(getValue('limit')) || 0;
  activeCrawlOutputDir = getValue('output');
  recentSavedCodes.clear();
  stats = {
    target: initialTarget,
    success: 0,
    skipped: 0,
    failed: 0,
    errors: 0,
    etaSecs: null,
    page: Math.max(1, Number(getValue('startPage')) || 1),
    phase: 'starting',
    hasStructuredProgress: false,
  };
  liveHeadline.textContent =
    activeInputMode === 'codes'
      ? `正在按批量清单抓取 ${initialTarget} 个番号...`
      : '正在连接站点并准备抓取...';
  ribbonHeadline.textContent = liveHeadline.textContent;
  recordCrawlHistoryEntry();
  setRunning(true, '抓取中', 'crawl');
  appendLog('command', ['jav', 'crawl', ...args].map(quoteArg).join(' '), new Date().toLocaleTimeString());
  showToast('已开始抓取，可点「去片库边抓边看」实时浏览', 'info');
  await runAction('crawl', args);
});

function recordCrawlHistoryEntry() {
  const search = getValue('search');
  const codesRaw = batchCodesInput.value.trim();
  const codes = parseBatchCodes(codesRaw);
  const limit = getValue('limit');
  const parts = [];
  if (activeInputMode === 'codes') {
    parts.push(`批量 ${codes.length} 番号`);
    if (codes[0]) parts.push(codes[0]);
  } else {
    parts.push(search || '最新列表');
    if (activeUncensored) parts.push('无码');
    if (activeCrawlSort === 'hot') parts.push('热度');
    if (getChecked('subOnly')) parts.push('字幕');
    parts.push(limit === '0' ? '全部' : `${limit || 10}部`);
  }
  const entry = {
    label: parts.join(' · '),
    inputMode: activeInputMode,
    search,
    codes: codesRaw,
    limit,
    sort: activeCrawlSort,
    uncensored: activeUncensored,
    subOnly: getChecked('subOnly'),
    output: getValue('output'),
    timestamp: new Date().toLocaleTimeString(),
  };
  crawlHistory = [
    entry,
    ...crawlHistory.filter(
      (item) =>
        !(
          item.inputMode === entry.inputMode &&
          item.search === entry.search &&
          item.codes === entry.codes &&
          item.output === entry.output &&
          item.uncensored === entry.uncensored &&
          item.subOnly === entry.subOnly
        ),
    ),
  ].slice(0, 12);
  renderCrawlHistory();
  window.javLauncher.saveCrawlHistory(entry).catch(() => {});
}

repairPostersBtn.addEventListener('click', async () => {
  const targetPath = resultDirInput.value.trim() || getValue('output');
  if (!targetPath) return showToast('请先打开片库目录', 'warn');
  const missing = resultItems.filter((item) => !item.imageUrl).length;
  if (missing === 0) return showToast('当前片库没有缺失封面', 'info');
  activeCrawlOutputDir = targetPath;
  stats = {
    target: missing,
    success: 0,
    skipped: 0,
    failed: 0,
    errors: 0,
    etaSecs: null,
    page: 1,
    phase: 'fetching',
    hasStructuredProgress: true,
  };
  liveHeadline.textContent = `正在补全 ${missing} 张缺失封面...`;
  ribbonHeadline.textContent = liveHeadline.textContent;
  setRunning(true, '补图中', 'repair');
  appendLog('command', `jav repair-posters -o ${quoteArg(targetPath)}`, new Date().toLocaleTimeString());
  const res = await window.javLauncher.startRepairPosters({
    targetPath,
    proxy: getValue('proxy') || null,
    base: getValue('base') || null,
    cookies: getValue('cookies') || null,
    noStrictSsl: getChecked('noStrictSsl'),
  });
  if (!res.ok) {
    showToast(res.error || '启动封面补全失败', 'error');
    if (!res.alreadyRunning) setRunning(false, '空闲');
  } else {
    showToast(`开始补全 ${missing} 张缺失封面`, 'info');
  }
});

startUpdateButton.addEventListener('click', async () => {
  liveHeadline.textContent = '正在获取最新防屏蔽地址...';
  setRunning(true, '更新中', 'update');
  appendLog('command', 'jav update', new Date().toLocaleTimeString());
  showToast('正在更新防屏蔽地址...', 'info');
  await runAction('update');
});

async function handleStopJob() {
  const result = await window.javLauncher.stopProcess();
  if (!result.ok) {
    const msg = result.error || '停止失败';
    appendLog('error', msg, new Date().toLocaleTimeString());
    showToast(msg, 'warn');
  } else {
    liveHeadline.textContent = '正在安全停止任务...';
    ribbonHeadline.textContent = '正在安全停止任务...';
    showToast('正在停止任务...', 'info');
  }
}

stopTaskButton.addEventListener('click', handleStopJob);
topStopBtn.addEventListener('click', handleStopJob);
ribbonStopBtn.addEventListener('click', handleStopJob);

chooseOutputButton.addEventListener('click', async () => {
  const selected = await window.javLauncher.selectOutput();
  if (selected) {
    outputInput.value = selected;
    if (!resultDirInput.value.trim()) {
      resultDirInput.value = selected;
      persistDirs({ outputDir: selected, resultDir: selected });
    } else {
      persistDirs({ outputDir: selected });
    }
    updatePreview();
  }
});

openOutputButton.addEventListener('click', async () => {
  const output = getValue('output');
  if (!output) {
    showToast('请先选择保存文件夹', 'warn');
    return;
  }
  const result = await window.javLauncher.openPath(output);
  if (!result.ok) showToast(result.error || '无法打开文件夹', 'error');
});

async function pickResultDir() {
  const selected = await window.javLauncher.selectOutput();
  if (selected) {
    resultDirInput.value = selected;
    persistDirs({ resultDir: selected });
    await loadResults();
  }
}

chooseResultDirButton.addEventListener('click', pickResultDir);
emptyChooseDir.addEventListener('click', pickResultDir);
loadResultsButton.addEventListener('click', () => loadResults());
openResultDirButton.addEventListener('click', async () => {
  const dir = resultDirInput.value.trim() || outputInput.value.trim();
  if (!dir) {
    showToast('请先选择片库文件夹', 'warn');
    return;
  }
  const result = await window.javLauncher.openPath(dir);
  if (!result.ok) showToast(result.error || '无法打开文件夹', 'error');
});

window.javLauncher.onProcessEvent((event) => {
  if (event.type === 'progress' && event.progress) {
    const p = event.progress;
    stats.hasStructuredProgress = true;
    stats.success = p.saved ?? stats.success;
    stats.target = p.target ?? stats.target;
    stats.skipped = p.skipped ?? stats.skipped;
    stats.failed = p.failed ?? stats.failed;
    stats.etaSecs = p.etaSecs ?? null;
    stats.page = p.page ?? stats.page;
    stats.phase = p.phase ?? stats.phase;
    if (p.lastTitle) {
      liveHeadline.textContent = `已入库：${p.lastTitle}`;
      ribbonHeadline.textContent = `最新入库：${p.lastTitle}`;
    } else if (p.phase === 'scanning') {
      liveHeadline.textContent = `正在扫描第 ${p.page} 页候选影片...`;
      ribbonHeadline.textContent = `正在扫描第 ${p.page} 页...`;
    }
    updateDashboard();
    return;
  }

  if (event.type === 'film_saved') {
    if (event.savedCode) {
      const code = event.savedCode.toUpperCase();
      recentSavedCodes.add(code);
      setTimeout(() => recentSavedCodes.delete(code), 4500);
    }
    if (typeof event.savedTotal === 'number') {
      stats.hasStructuredProgress = true;
      stats.success = Math.max(stats.success, event.savedTotal);
      updateDashboard();
    }
    scheduleLiveLibraryRefresh();
    return;
  }

  appendLog(event.type, event.message, event.timestamp);
  if (event.type === 'stdout' && isJobRunning && event.message?.startsWith('已下载封面:')) {
    scheduleLiveLibraryRefresh();
  }
  if (event.message && !['debug'].includes(event.type)) {
    liveHeadline.textContent = event.message;
    if (isJobRunning) ribbonHeadline.textContent = event.message;
  }

  if (['closed', 'error', 'stopped'].includes(event.type)) {
    if (liveRefreshTimer) {
      clearTimeout(liveRefreshTimer);
      liveRefreshTimer = null;
    }
    setRunning(false, '空闲');
    if (event.type === 'closed') {
      showToast(event.message || '任务已完成', 'success');
    } else if (event.type === 'stopped') {
      showToast('已停止任务', 'warn');
    } else if (event.type === 'error') {
      showToast(event.message || '任务出错', 'error');
    }
    if (event.jobKind === 'update' && event.type === 'closed') {
      refreshEnvStatus();
    }
    if (event.jobKind !== 'update' && (event.type === 'closed' || event.type === 'stopped')) {
      const crawlDir = normalizeDirPath(activeCrawlOutputDir);
      const currentLibDir = normalizeDirPath(resultDirInput.value);
      const onCrawlerTab = views.crawler.classList.contains('active');
      if (crawlDir && (!currentLibDir || onCrawlerTab)) {
        resultDirInput.value = crawlDir;
        persistDirs({ resultDir: crawlDir });
      }
      loadResults({ silent: true, preserveState: true });
    }
  }
});

/* ═══ Library Loading, Filtering, Sorting & Rendering ═══ */
async function loadResults(options = {}) {
  const seq = ++loadResultsSeq;
  const outputDir = resultDirInput.value.trim() || getValue('output');
  const prevScrollTop = options.preserveState ? libraryScroll.scrollTop : 0;
  const prevDetailTitle = options.preserveState && activeDetailItem ? activeDetailItem.title : null;
  const result = await window.javLauncher.loadResults(outputDir);
  if (seq !== loadResultsSeq) return;

  if (!result.ok) {
    if (options.preserveState && resultItems.length > 0) {
      return;
    }
    resultItems = [];
    currentFiltered = [];
    buildActressFilter();
    updateScopeCounts();
    renderResults();
    if (!options.silent) {
      emptyTitle.textContent = '未能读取片库文件';
      resultsMessage.textContent = result.error || '未找到 filmData.json';
      showToast(result.error || '读取失败', 'warn');
    }
    return;
  }

  resultItems = result.items || [];
  resultDirInput.value = result.outputDir || outputDir;
  persistDirs({ resultDir: resultDirInput.value });
  if (!options.preserveState) {
    activeActressFilter = null;
    activePrefixFilter = null;
    activeCategoryFilter = null;
    heroIndex = 0;
    selectedTitles.clear();
    if (isSelectMode) {
      isSelectMode = false;
      views.library.classList.remove('select-mode-active');
      updateBatchBar();
    }
  }
  buildActressFilter();
  updateScopeCounts();
  updateDashboard();
  renderResults(
    options.preserveState ? { minRendered: renderedCount, preserveScroll: true } : {},
  );
  if (options.preserveState) {
    libraryScroll.scrollTop = prevScrollTop;
    if (prevDetailTitle && detailModal.classList.contains('open')) {
      const nextIdx = currentFiltered.findIndex((item) => item.title === prevDetailTitle);
      if (nextIdx >= 0) {
        activeDetailIndex = nextIdx;
        activeDetailItem = currentFiltered[nextIdx];
        detailIndexLabel.textContent = `${nextIdx + 1} / ${currentFiltered.length}`;
        detailPrevBtn.disabled = nextIdx <= 0;
        detailNextBtn.disabled = nextIdx >= currentFiltered.length - 1;
      }
    }
  }
  if (!options.silent) {
    showToast(`已载入 ${resultItems.length} 部影片`, 'success');
  }
}

function updateScopeCounts() {
  const total = resultItems.length;
  const withMag = resultItems.filter((item) => (item.magnetLinks || []).length > 0).length;
  const favCount = resultItems.filter((item) => item.favorite).length;
  const watchedCount = resultItems.filter((item) => item.watched).length;
  const missingPosters = resultItems.filter((item) => !item.imageUrl).length;
  scopeAllCount.textContent = String(total);
  scopeMagnetCount.textContent = String(withMag);
  scopeEmptyCount.textContent = String(total - withMag);
  scopeFavCount.textContent = String(favCount);
  scopeWatchedCount.textContent = String(watchedCount);
  navLibraryCount.textContent = String(total);
  navLibraryCount.hidden = total === 0;
  missingPosterCount.textContent = String(missingPosters);
  repairPostersBtn.hidden = missingPosters === 0;
}

function getCodePrefix(item) {
  if (item.codePrefix) return item.codePrefix;
  const m = String(item.code || '').match(/^[A-Z]+/i);
  return m ? m[0].toUpperCase() : '';
}

function getHotScore(item) {
  if (typeof item.hotScore === 'number') return item.hotScore;
  const mags = item.magnetLinks || [];
  let score = mags.length * 12;
  if ((item.tags || []).some((t) => t.includes('字幕'))) score += 30;
  if (parseSizeToMb(largestMagnet(item)?.size) >= 6144) score += 10;
  return score;
}

function findActressAvatar(name) {
  const hit = resultItems.find((item) => (item.actress || []).includes(name) && item.imageUrl);
  return hit?.imageUrl || null;
}

function renderHighlighted(container, text, query) {
  container.textContent = '';
  const source = String(text || '');
  const q = String(query || '').trim();
  if (!q) {
    container.textContent = source;
    return;
  }
  const lower = source.toLowerCase();
  const needle = q.toLowerCase();
  let start = 0;
  let pos = lower.indexOf(needle, start);
  while (pos !== -1) {
    if (pos > start) container.appendChild(document.createTextNode(source.slice(start, pos)));
    const mark = document.createElement('mark');
    mark.className = 'hl';
    mark.textContent = source.slice(pos, pos + needle.length);
    container.appendChild(mark);
    start = pos + needle.length;
    pos = lower.indexOf(needle, start);
  }
  if (start < source.length) {
    container.appendChild(document.createTextNode(source.slice(start)));
  }
}

function getFilteredItems() {
  const query = resultSearchInput.value.trim().toLowerCase();
  const filtered = resultItems.filter((item) => {
    const magLen = (item.magnetLinks || []).length;
    if (activeScope === 'has-magnet' && magLen === 0) return false;
    if (activeScope === 'no-magnet' && magLen > 0) return false;
    if (activeScope === 'favorite' && !item.favorite) return false;
    if (activeScope === 'watched' && !item.watched) return false;
    if (activeActressFilter && !(item.actress || []).includes(activeActressFilter)) return false;
    if (activePrefixFilter && getCodePrefix(item) !== activePrefixFilter) return false;
    if (activeCategoryFilter && !(item.category || []).includes(activeCategoryFilter)) return false;
    if (!query) return true;
    return [
      item.title,
      item.code,
      getCodePrefix(item),
      item.releaseDate || '',
      ...(item.tags || []),
      ...(item.category || []),
      ...(item.actress || []),
      ...(item.magnetLinks || []).map((m) => `${m.size} ${m.link}`),
    ]
      .join(' ')
      .toLowerCase()
      .includes(query);
  });

  if (activeSort === 'hot-desc') {
    return [...filtered].sort((a, b) => getHotScore(b) - getHotScore(a));
  }
  if (activeSort === 'code-asc') {
    return [...filtered].sort((a, b) => (a.code || a.title).localeCompare(b.code || b.title));
  }
  if (activeSort === 'magnets-desc') {
    return [...filtered].sort((a, b) => (b.magnetLinks?.length || 0) - (a.magnetLinks?.length || 0));
  }
  if (activeSort === 'size-desc') {
    return [...filtered].sort(
      (a, b) => parseSizeToMb(largestMagnet(b)?.size) - parseSizeToMb(largestMagnet(a)?.size),
    );
  }
  return filtered;
}

function renderSearchMatches(query) {
  const q = query.trim().toLowerCase();
  searchMatches.innerHTML = '';
  if (!q || resultItems.length === 0) {
    searchMatches.hidden = true;
    return;
  }

  const matchedActresses = new Map();
  const matchedPrefixes = new Map();
  resultItems.forEach((item) => {
    (item.actress || []).forEach((name) => {
      if (name && name.toLowerCase().includes(q)) {
        matchedActresses.set(name, (matchedActresses.get(name) || 0) + 1);
      }
    });
    const prefix = getCodePrefix(item);
    if (prefix && (prefix.toLowerCase().includes(q) || String(item.code || '').toLowerCase().includes(q))) {
      matchedPrefixes.set(prefix, (matchedPrefixes.get(prefix) || 0) + 1);
    }
  });

  const actressList = [...matchedActresses.entries()].sort((a, b) => b[1] - a[1]).slice(0, 6);
  const prefixList = [...matchedPrefixes.entries()].sort((a, b) => b[1] - a[1]).slice(0, 6);
  if (actressList.length === 0 && prefixList.length === 0) {
    searchMatches.hidden = true;
    return;
  }

  if (actressList.length > 0) {
    const label = document.createElement('span');
    label.className = 'match-group-label';
    label.textContent = '命中人物';
    searchMatches.appendChild(label);
    actressList.forEach(([name, count]) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'match-pill';
      const avatar = findActressAvatar(name);
      if (avatar) {
        const img = document.createElement('img');
        img.className = 'match-pill-avatar';
        img.src = avatar;
        img.alt = name;
        btn.appendChild(img);
      }
      btn.appendChild(document.createTextNode(`${name} (${count})`));
      btn.addEventListener('click', () => selectActressProfile(name));
      searchMatches.appendChild(btn);
    });
  }

  if (prefixList.length > 0) {
    const label = document.createElement('span');
    label.className = 'match-group-label';
    label.textContent = '命中番号系列';
    searchMatches.appendChild(label);
    prefixList.forEach(([prefix, count]) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'match-pill code-pill';
      btn.textContent = `${prefix} (${count})`;
      btn.addEventListener('click', () => {
        activePrefixFilter = prefix;
        resultSearchInput.value = '';
        activeFacet = 'prefix';
        facetTabs.forEach((t) => t.classList.toggle('active', t.dataset.facet === 'prefix'));
        buildActressFilter();
        renderResults();
      });
      searchMatches.appendChild(btn);
    });
  }

  searchMatches.hidden = false;
}

function selectActressProfile(name) {
  activeActressFilter = name;
  resultSearchInput.value = '';
  activeFacet = 'actress';
  facetTabs.forEach((t) => t.classList.toggle('active', t.dataset.facet === 'actress'));
  buildActressFilter();
  renderResults();
}

function renderPersonBanner(filtered) {
  if (!activeActressFilter) {
    personBanner.hidden = true;
    return;
  }
  const films = filtered.filter((item) => (item.actress || []).includes(activeActressFilter));
  const totalMags = films.reduce((sum, item) => sum + (item.magnetLinks?.length || 0), 0);
  let biggest = null;
  films.forEach((item) => {
    const m = largestMagnet(item);
    if (m && parseSizeToMb(m.size) > parseSizeToMb(biggest?.size)) biggest = m;
  });

  personAvatar.innerHTML = '';
  const avatarUrl = findActressAvatar(activeActressFilter);
  if (avatarUrl) {
    const img = document.createElement('img');
    img.src = avatarUrl;
    img.alt = activeActressFilter;
    personAvatar.appendChild(img);
  } else {
    personAvatar.textContent = activeActressFilter.slice(0, 1);
  }
  personName.textContent = activeActressFilter;
  personStats.textContent = `当前片库收录 ${films.length} 部影片 · 共 ${totalMags} 条磁力${biggest?.size ? ` · 最大单文件 ${biggest.size}` : ''}`;
  personBanner.hidden = false;
}

function renderHero(filtered) {
  const query = resultSearchInput.value.trim();
  if (filtered.length === 0 || query || activeActressFilter) {
    heroPool = [];
    heroItem = null;
    heroSpotlight.hidden = true;
    return;
  }
  heroPool = filtered.filter((item) => item.imageUrl).slice(0, 8);
  if (heroPool.length === 0) heroPool = filtered.slice(0, 5);
  if (heroIndex >= heroPool.length) heroIndex = 0;
  const featured = heroPool[heroIndex];
  heroItem = featured;

  heroSpotlight.hidden = false;
  heroPrevBtn.hidden = heroPool.length <= 1;
  heroNextBtn.hidden = heroPool.length <= 1;
  heroBackdrop.style.backgroundImage = featured.imageUrl ? `url("${featured.imageUrl}")` : 'none';
  heroCode.textContent = featured.code || '';
  heroTitle.textContent = featured.title || featured.code || '未命名影片';

  heroTags.innerHTML = '';
  (featured.tags || []).slice(0, 2).forEach((t) => heroTags.appendChild(createTag(t, 'code')));
  (featured.actress || []).slice(0, 3).forEach((name) =>
    heroTags.appendChild(createTag(name, 'actress', () => selectActressProfile(name))),
  );
  (featured.category || []).slice(0, 3).forEach((name) => heroTags.appendChild(createTag(name, 'category')));
  const topMag = largestMagnet(featured);
  if (topMag?.size) heroTags.appendChild(createTag(topMag.size, 'size'));

  heroPoster.innerHTML = '';
  mountPosterImage(heroPoster, featured.imageUrl, featured.title, featured.code, { lazy: false });

  const hasMag = (featured.magnetLinks || []).length > 0;
  heroCopyMagnet.disabled = !hasMag;
  heroOpenMagnet.disabled = !hasMag;
}

heroPrevBtn.addEventListener('click', () => {
  if (heroPool.length <= 1) return;
  heroIndex = (heroIndex - 1 + heroPool.length) % heroPool.length;
  renderHero(currentFiltered);
});
heroNextBtn.addEventListener('click', () => {
  if (heroPool.length <= 1) return;
  heroIndex = (heroIndex + 1) % heroPool.length;
  renderHero(currentFiltered);
});

personClearBtn.addEventListener('click', () => {
  activeActressFilter = null;
  updateChipStates();
  renderResults();
});
personExportBtn.addEventListener('click', () => exportMagnetsButton.click());
personCrawlMore.addEventListener('click', () => {
  if (!activeActressFilter) return;
  setInputMode('search');
  document.getElementById('search').value = activeActressFilter;
  activeCrawlSort = 'hot';
  crawlSortButtons.forEach((item) => item.classList.toggle('active', item.dataset.crawlSort === 'hot'));
  updatePreview();
  switchView('crawler');
  showToast(`已填入「${activeActressFilter}」并切换为按热度优先`, 'info');
});

function renderResults(options = {}) {
  const prevScroll = options.preserveScroll ? libraryScroll.scrollTop : 0;
  const targetMinRendered = Math.max(RENDER_BATCH_SIZE, options.minRendered || 0);
  const query = resultSearchInput.value.trim();
  clearSearchBtn.hidden = !query;
  searchKbd.hidden = Boolean(query);

  const filtered = getFilteredItems();
  currentFiltered = filtered;

  // Keep multi-select strictly scoped to currently visible filtered items (WYSIWYG safety).
  if (selectedTitles.size > 0) {
    const visibleTitles = new Set(filtered.map((item) => item.title));
    for (const title of Array.from(selectedTitles)) {
      if (!visibleTitles.has(title)) selectedTitles.delete(title);
    }
  }

  filterBar.hidden = resultItems.length === 0;
  const hasActiveFilter = Boolean(
    query || activeActressFilter || activePrefixFilter || activeCategoryFilter || activeScope !== 'all',
  );
  resetFiltersBtn.hidden = !hasActiveFilter;
  resultStats.textContent = hasActiveFilter ? `筛选 ${filtered.length} / ${resultItems.length}` : '';

  updateDashboard(filtered.length);
  renderSearchMatches(query);
  renderPersonBanner(filtered);
  renderHero(filtered);

  resultsList.innerHTML = '';
  renderedCount = 0;
  if (lazyObserver) {
    lazyObserver.disconnect();
    lazyObserver = null;
  }
  if (filtered.length === 0) {
    galleryLoadMore.hidden = true;
    emptyState.hidden = false;
    if (resultItems.length > 0) {
      emptyTitle.textContent = '没有匹配的影片';
      resultsMessage.textContent = '换个关键词或点上方「重置筛选」看看。';
    }
    updateBatchBar();
    return;
  }

  emptyState.hidden = true;
  appendNextGalleryBatch(targetMinRendered);
  if (renderedCount < currentFiltered.length && typeof IntersectionObserver !== 'undefined') {
    lazyObserver = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          appendNextGalleryBatch();
        }
      },
      { root: libraryScroll, rootMargin: '360px 0px' },
    );
    lazyObserver.observe(galleryLoadMore);
  }
  if (options.preserveScroll) {
    libraryScroll.scrollTop = prevScroll;
  }
  updateBatchBar();
}

function appendNextGalleryBatch(batchSize = RENDER_BATCH_SIZE) {
  if (renderedCount >= currentFiltered.length) {
    galleryLoadMore.hidden = true;
    return;
  }
  const nextEnd = Math.min(renderedCount + batchSize, currentFiltered.length);
  const fragment = document.createDocumentFragment();
  for (let idx = renderedCount; idx < nextEnd; idx += 1) {
    const item = currentFiltered[idx];
    fragment.appendChild(
      activeDensity === 'list' ? createResultRow(item, idx) : createResultCard(item, idx),
    );
  }
  resultsList.appendChild(fragment);
  renderedCount = nextEnd;
  const remaining = currentFiltered.length - renderedCount;
  galleryLoadMore.hidden = remaining <= 0;
  if (remaining > 0) {
    loadMoreCardsBtn.textContent = `加载更多影片（剩余 ${remaining} 部）`;
  }
}

loadMoreCardsBtn.addEventListener('click', () => appendNextGalleryBatch());

function createPosterPlaceholder(code) {
  const box = document.createElement('div');
  box.className = 'no-poster-art';
  box.innerHTML = ICONS.film;
  const label = document.createElement('span');
  label.textContent = code || 'NO POSTER';
  box.appendChild(label);
  return box;
}

function mountPosterImage(container, url, alt, code, { lazy = true } = {}) {
  if (!url) {
    container.appendChild(createPosterPlaceholder(code));
    return;
  }
  container.classList.add('is-loading');
  const img = document.createElement('img');
  img.className = 'poster-img';
  img.alt = alt || 'poster';
  img.decoding = 'async';
  if (lazy) img.loading = 'lazy';
  const finish = () => {
    container.classList.remove('is-loading');
    img.classList.add('is-loaded');
  };
  img.addEventListener('load', finish, { once: true });
  img.addEventListener(
    'error',
    () => {
      container.classList.remove('is-loading');
      img.remove();
      container.appendChild(createPosterPlaceholder(code));
    },
    { once: true },
  );
  img.src = url;
  if (img.complete && img.naturalWidth > 0) {
    finish();
  }
  container.appendChild(img);
}

function createResultCard(item, idx) {
  const query = resultSearchInput.value.trim();
  const card = document.createElement('article');
  const isJustSaved = Boolean(item.code && recentSavedCodes.has(item.code.toUpperCase()));
  const isSelected = isSelectMode && selectedTitles.has(item.title);
  card.className = `result-card${isJustSaved ? ' card-just-saved' : ''}${isSelected ? ' is-selected' : ''}`;
  card.dataset.filmTitle = item.title;
  card.tabIndex = 0;

  const posterWrap = document.createElement('div');
  posterWrap.className = 'poster-wrap';
  mountPosterImage(posterWrap, item.imageUrl, item.title, item.code, { lazy: true });

  const scrim = document.createElement('div');
  scrim.className = 'poster-scrim';
  posterWrap.appendChild(scrim);

  if (isSelectMode) {
    const check = document.createElement('span');
    check.className = 'card-select-check';
    check.innerHTML = ICONS.check;
    posterWrap.appendChild(check);
  }

  const badgesLeft = document.createElement('div');
  badgesLeft.className = 'poster-badges-left';
  if (isSelectMode) badgesLeft.style.left = '36px';
  if (item.code) {
    const codeBadge = document.createElement('span');
    codeBadge.className = 'poster-code-badge';
    renderHighlighted(codeBadge, item.code, query);
    badgesLeft.appendChild(codeBadge);
  }
  if ((item.tags || []).some((t) => t.includes('字幕'))) {
    const subTag = document.createElement('span');
    subTag.className = 'poster-tag-sub';
    subTag.textContent = '字幕';
    badgesLeft.appendChild(subTag);
  } else if ((item.tags || []).some((t) => t.includes('高清'))) {
    const hdTag = document.createElement('span');
    hdTag.className = 'poster-tag-hd';
    hdTag.textContent = 'HD';
    badgesLeft.appendChild(hdTag);
  }
  posterWrap.appendChild(badgesLeft);

  const topRight = document.createElement('div');
  topRight.className = 'card-top-right';
  const stateBadges = document.createElement('span');
  stateBadges.className = 'card-state-group';
  renderCardStateBadges(stateBadges, item);
  topRight.appendChild(stateBadges);

  const favBtn = document.createElement('button');
  favBtn.type = 'button';
  favBtn.className = `card-fav-btn${item.favorite ? ' is-active' : ''}`;
  favBtn.title = item.favorite ? '取消收藏' : '加入收藏';
  favBtn.innerHTML = item.favorite ? ICONS.starFilled : ICONS.star;
  favBtn.addEventListener('click', (event) => {
    event.stopPropagation();
    toggleFilmFlag(item, 'favorite');
  });
  topRight.appendChild(favBtn);
  posterWrap.appendChild(topRight);

  const topMag = largestMagnet(item);
  if (item.magnetLinks.length > 0) {
    const magBadge = document.createElement('span');
    magBadge.className = 'card-magnet-badge';
    magBadge.textContent = topMag?.size || `${item.magnetLinks.length} 磁力`;
    posterWrap.appendChild(magBadge);
  }

  const hoverActions = document.createElement('div');
  hoverActions.className = 'card-hover-actions';
  if (topMag && !isSelectMode) {
    const quickCopy = document.createElement('button');
    quickCopy.type = 'button';
    quickCopy.className = 'card-quick-btn';
    quickCopy.innerHTML = `${ICONS.copy}<span>复制磁力</span>`;
    quickCopy.addEventListener('click', (event) => {
      event.stopPropagation();
      copyText(topMag.link, `已复制 ${item.code || '磁力链接'}`);
    });
    const quickDl = document.createElement('button');
    quickDl.type = 'button';
    quickDl.className = 'card-quick-btn';
    if (isDownloaderConfigured()) {
      quickDl.innerHTML = `${ICONS.send}<span>推送</span>`;
      quickDl.addEventListener('click', (event) => {
        event.stopPropagation();
        pushMagnetsToDownloader([topMag.link], [item]);
      });
    } else {
      quickDl.innerHTML = `${ICONS.external}<span>下载</span>`;
      quickDl.addEventListener('click', (event) => {
        event.stopPropagation();
        openMagnet(topMag.link);
      });
    }
    hoverActions.append(quickCopy, quickDl);
  }
  posterWrap.appendChild(hoverActions);

  const body = document.createElement('div');
  body.className = 'card-body';

  const title = document.createElement('div');
  title.className = 'card-title';
  renderHighlighted(title, item.title || item.code || '未命名影片', query);
  body.appendChild(title);

  const metaRow = document.createElement('div');
  metaRow.className = 'card-meta-row';
  (item.actress || []).slice(0, 2).forEach((name) => {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'card-actress-btn';
    renderHighlighted(btn, name, query);
    btn.addEventListener('click', (event) => {
      event.stopPropagation();
      selectActressProfile(name);
    });
    metaRow.appendChild(btn);
  });
  if (item.releaseDate) {
    const dateSpan = document.createElement('span');
    dateSpan.className = 'card-date';
    dateSpan.textContent = item.releaseDate;
    metaRow.appendChild(dateSpan);
  } else if (!item.actress?.length) {
    const fallback = document.createElement('span');
    fallback.className = 'card-summary';
    fallback.textContent = (item.category || []).slice(0, 2).join(' · ') || '暂无标签';
    metaRow.appendChild(fallback);
  }
  body.appendChild(metaRow);

  card.append(posterWrap, body);
  card.addEventListener('click', () => {
    if (isSelectMode) {
      toggleSelectItem(item, card);
    } else {
      openDetailByIndex(idx);
    }
  });
  card.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      if (isSelectMode) toggleSelectItem(item, card);
      else openDetailByIndex(idx);
    }
  });
  return card;
}

function createResultRow(item, idx) {
  const query = resultSearchInput.value.trim();
  const row = document.createElement('article');
  const isSelected = isSelectMode && selectedTitles.has(item.title);
  row.className = `result-row${isSelected ? ' is-selected' : ''}`;
  row.dataset.filmTitle = item.title;
  row.tabIndex = 0;

  if (isSelectMode) {
    const check = document.createElement('span');
    check.className = 'row-select-check';
    check.innerHTML = ICONS.check;
    row.appendChild(check);
  }

  const thumb = document.createElement('div');
  thumb.className = 'row-thumb';
  mountPosterImage(thumb, item.imageUrl, item.title, item.code, { lazy: true });

  const main = document.createElement('div');
  main.className = 'row-main';
  const titleLine = document.createElement('div');
  titleLine.className = 'row-title-line';
  if (item.code) {
    const code = document.createElement('span');
    code.className = 'row-code';
    renderHighlighted(code, item.code, query);
    titleLine.appendChild(code);
  }
  const title = document.createElement('span');
  title.className = 'row-title';
  renderHighlighted(title, item.title || item.code || '未命名影片', query);
  titleLine.appendChild(title);

  const sub = document.createElement('div');
  sub.className = 'row-sub';
  const parts = [];
  if (item.actress?.length) parts.push(item.actress.join(' / '));
  if (item.category?.length) parts.push(item.category.slice(0, 4).join(' · '));
  sub.textContent = parts.join(' · ') || '无标签';
  main.append(titleLine, sub);

  const actions = document.createElement('div');
  actions.className = 'row-actions';
  const rowFavBtn = document.createElement('button');
  rowFavBtn.type = 'button';
  rowFavBtn.className = `btn-secondary btn-xs row-fav-btn${item.favorite ? ' is-active' : ''}`;
  rowFavBtn.title = item.favorite ? '取消收藏' : '加入收藏';
  rowFavBtn.innerHTML = item.favorite ? ICONS.starFilled : ICONS.star;
  rowFavBtn.addEventListener('click', (event) => {
    event.stopPropagation();
    toggleFilmFlag(item, 'favorite');
  });
  actions.appendChild(rowFavBtn);

  const topMag = largestMagnet(item);
  if (topMag) {
    const sizeBadge = document.createElement('span');
    sizeBadge.className = 'row-size-badge';
    sizeBadge.textContent = topMag.size || `${item.magnetLinks.length} 磁力`;
    actions.appendChild(sizeBadge);

    const copyBtn = document.createElement('button');
    copyBtn.type = 'button';
    copyBtn.className = 'btn-secondary btn-xs';
    copyBtn.innerHTML = `${ICONS.copy}<span>复制</span>`;
    copyBtn.addEventListener('click', (event) => {
      event.stopPropagation();
      copyText(topMag.link, `已复制 ${item.code || '磁力链接'}`);
    });
    actions.appendChild(copyBtn);

    if (isDownloaderConfigured()) {
      const pushBtn = document.createElement('button');
      pushBtn.type = 'button';
      pushBtn.className = 'btn-accent btn-xs';
      pushBtn.innerHTML = `${ICONS.send}<span>推送</span>`;
      pushBtn.addEventListener('click', (event) => {
        event.stopPropagation();
        pushMagnetsToDownloader([topMag.link], [item]);
      });
      actions.appendChild(pushBtn);
    }

    const openBtn = document.createElement('button');
    openBtn.type = 'button';
    openBtn.className = 'btn-secondary btn-xs';
    openBtn.innerHTML = `${ICONS.external}<span>下载</span>`;
    openBtn.addEventListener('click', (event) => {
      event.stopPropagation();
      openMagnet(topMag.link);
    });
    actions.appendChild(openBtn);
  }

  row.append(thumb, main, actions);
  row.addEventListener('click', () => {
    if (isSelectMode) toggleSelectItem(item, row);
    else openDetailByIndex(idx);
  });
  row.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      if (isSelectMode) toggleSelectItem(item, row);
      else openDetailByIndex(idx);
    }
  });
  return row;
}

function buildActressFilter() {
  actressFilterContainer.innerHTML = '';
  const counts = {};
  resultItems.forEach((item) => {
    if (activeFacet === 'prefix') {
      const prefix = getCodePrefix(item);
      if (prefix) counts[prefix] = (counts[prefix] || 0) + 1;
    } else {
      const field = activeFacet === 'category' ? 'category' : 'actress';
      (item[field] || []).forEach((name) => {
        if (name) counts[name] = (counts[name] || 0) + 1;
      });
    }
  });

  const sorted = Object.entries(counts)
    .sort((a, b) => b[1] - a[1])
    .slice(0, 36);

  if (sorted.length === 0) return;

  const allChip = document.createElement('button');
  allChip.type = 'button';
  allChip.className = 'actress-chip';
  allChip.textContent =
    activeFacet === 'category'
      ? '全部分类'
      : activeFacet === 'prefix'
        ? '全部系列'
        : '全部演员';
  allChip.addEventListener('click', () => {
    if (activeFacet === 'category') activeCategoryFilter = null;
    else if (activeFacet === 'prefix') activePrefixFilter = null;
    else activeActressFilter = null;
    updateChipStates();
    renderResults();
  });
  actressFilterContainer.appendChild(allChip);

  sorted.forEach(([name, count]) => {
    const chip = document.createElement('button');
    chip.type = 'button';
    chip.className = 'actress-chip';
    chip.dataset.facetValue = name;
    if (activeFacet === 'actress') {
      const avatar = findActressAvatar(name);
      if (avatar) {
        const img = document.createElement('img');
        img.className = 'actress-chip-avatar';
        img.src = avatar;
        img.alt = name;
        chip.appendChild(img);
      }
    }
    chip.appendChild(document.createTextNode(`${name} `));
    const badge = document.createElement('span');
    badge.className = 'chip-count';
    badge.textContent = String(count);
    chip.appendChild(badge);
    chip.addEventListener('click', () => {
      if (activeFacet === 'category') {
        activeCategoryFilter = activeCategoryFilter === name ? null : name;
      } else if (activeFacet === 'prefix') {
        activePrefixFilter = activePrefixFilter === name ? null : name;
      } else {
        activeActressFilter = activeActressFilter === name ? null : name;
      }
      updateChipStates();
      renderResults();
    });
    actressFilterContainer.appendChild(chip);
  });
  updateChipStates();
}

function updateChipStates() {
  const activeValue =
    activeFacet === 'category'
      ? activeCategoryFilter
      : activeFacet === 'prefix'
        ? activePrefixFilter
        : activeActressFilter;
  actressFilterContainer.querySelectorAll('.actress-chip').forEach((chip) => {
    if (!chip.dataset.facetValue) {
      chip.classList.toggle('active', !activeValue);
    } else {
      chip.classList.toggle('active', chip.dataset.facetValue === activeValue);
    }
  });
}

facetTabs.forEach((tab) => {
  tab.addEventListener('click', () => {
    activeFacet = ['category', 'prefix'].includes(tab.dataset.facet) ? tab.dataset.facet : 'actress';
    facetTabs.forEach((item) => item.classList.toggle('active', item === tab));
    buildActressFilter();
  });
});

function applyDensity(density) {
  activeDensity = ['large', 'compact', 'list'].includes(density) ? density : 'large';
  localStorage.setItem(STORAGE_KEY_DENSITY, activeDensity);
  resultsList.className = `poster-grid density-${activeDensity}`;
  densityButtons.forEach((btn) => btn.classList.toggle('active', btn.dataset.density === activeDensity));
}

densityButtons.forEach((btn) => {
  btn.addEventListener('click', () => {
    applyDensity(btn.dataset.density);
    renderResults();
  });
});

scopeButtons.forEach((btn) => {
  btn.addEventListener('click', () => {
    activeScope = btn.dataset.scope;
    scopeButtons.forEach((item) => item.classList.toggle('active', item === btn));
    renderResults();
  });
});

sortSelect.addEventListener('change', () => {
  activeSort = sortSelect.value;
  renderResults();
});

resultSearchInput.addEventListener('input', renderResults);
clearSearchBtn.addEventListener('click', () => {
  resultSearchInput.value = '';
  resultSearchInput.focus();
  renderResults();
});
resetFiltersBtn.addEventListener('click', () => {
  resultSearchInput.value = '';
  activeActressFilter = null;
  activePrefixFilter = null;
  activeCategoryFilter = null;
  activeScope = 'all';
  scopeButtons.forEach((item) => item.classList.toggle('active', item.dataset.scope === 'all'));
  updateChipStates();
  renderResults();
});

heroOpenDetail.addEventListener('click', () => {
  if (!heroItem) return;
  const idx = currentFiltered.indexOf(heroItem);
  openDetailByIndex(idx >= 0 ? idx : 0);
});
heroPosterFrame.addEventListener('click', () => heroOpenDetail.click());
heroCopyMagnet.addEventListener('click', () => {
  const top = largestMagnet(heroItem);
  if (top) copyText(top.link, `已复制 ${heroItem.code || '磁力链接'}`);
});
heroOpenMagnet.addEventListener('click', () => {
  const top = largestMagnet(heroItem);
  if (top) openMagnet(top.link);
});

/* ═══ Export Magnets ═══ */
exportMagnetsButton.addEventListener('click', async () => {
  const filtered = getFilteredItems();
  const lines = [];
  let exportedCount = 0;
  filtered.forEach((item) => {
    if (!item.magnetLinks || item.magnetLinks.length === 0) return;
    exportedCount += 1;
    const label = [item.code, ...(item.actress || [])].filter(Boolean).join(' - ') || item.title;
    lines.push(`# ${label}`);
    item.magnetLinks.forEach((m) => lines.push(m.link));
    lines.push('');
  });

  if (lines.length === 0) {
    const msg = '当前列表里没有磁力链接可导出';
    appendLog('warn', msg, new Date().toLocaleTimeString());
    showToast(msg, 'warn');
    return;
  }

  const defaultName = activeActressFilter
    ? `${activeActressFilter}_magnets.txt`
    : 'all_magnets.txt';
  const saveResult = await window.javLauncher.saveFileDialog(defaultName);
  if (!saveResult.ok) return;

  const writeResult = await window.javLauncher.writeFile(saveResult.filePath, lines.join('\n'));
  if (writeResult.ok) {
    const msg = `已导出 ${exportedCount} 部影片的磁力链接到: ${saveResult.filePath}`;
    appendLog('success', msg, new Date().toLocaleTimeString());
    showToast(`已导出 ${exportedCount} 部影片磁力链接`, 'success');
  } else {
    appendLog('error', writeResult.error || '导出失败', new Date().toLocaleTimeString());
    showToast(writeResult.error || '导出失败', 'error');
  }
});

/* ═══ Theater Detail Modal & Lightbox ═══ */
function createTag(text, type, onClick = null) {
  const tag = document.createElement(onClick ? 'button' : 'span');
  if (onClick) tag.type = 'button';
  tag.className = `tag ${type}`;
  tag.textContent = text;
  if (onClick) tag.addEventListener('click', onClick);
  return tag;
}
function createMetaLine(label, value) {
  const line = document.createElement('p');
  const name = document.createElement('span');
  name.textContent = label;
  const text = document.createElement('b');
  text.textContent = value || '-';
  line.append(name, text);
  return line;
}
function joinList(value) {
  return Array.isArray(value) && value.length > 0 ? value.join(' / ') : '-';
}

function openDetailByIndex(index) {
  if (index < 0 || index >= currentFiltered.length) return;
  activeDetailIndex = index;
  const item = currentFiltered[index];
  activeDetailItem = item;

  detailAmbient.style.backgroundImage = item.imageUrl ? `url("${item.imageUrl}")` : 'none';
  detailIndexLabel.textContent = `${index + 1} / ${currentFiltered.length}`;
  detailPrevBtn.disabled = index <= 0;
  detailNextBtn.disabled = index >= currentFiltered.length - 1;

  detailPoster.innerHTML = '';
  if (item.imageUrl) {
    detailPoster.classList.remove('no-zoom');
    mountPosterImage(detailPoster, item.imageUrl, item.title, item.code, { lazy: false });
  } else {
    detailPoster.classList.add('no-zoom');
    detailPoster.appendChild(createPosterPlaceholder(item.code));
  }

  detailTags.innerHTML = '';
  if (item.code) detailTags.appendChild(createTag(item.code, 'code'));
  (item.actress || []).forEach((name) => {
    detailTags.appendChild(
      createTag(name, 'actress', () => {
        activeActressFilter = name;
        updateChipStates();
        closeDetailModal();
        renderResults();
        showToast(`已筛选演员：${name}`, 'info');
      }),
    );
  });
  (item.category || []).forEach((name) => {
    detailTags.appendChild(
      createTag(name, 'category', () => {
        resultSearchInput.value = name;
        closeDetailModal();
        renderResults();
      }),
    );
  });

  detailTitle.textContent = item.title || item.code || '未命名影片';
  detailMeta.innerHTML = '';
  detailMeta.appendChild(createMetaLine('番号', item.code || '-'));
  if (item.releaseDate) detailMeta.appendChild(createMetaLine('发行', item.releaseDate));
  detailMeta.appendChild(createMetaLine('演员', joinList(item.actress)));
  detailMeta.appendChild(createMetaLine('分类', joinList(item.category)));

  const magnets = item.magnetLinks || [];
  detailMagnetCount.textContent = `${magnets.length} 条`;
  detailMagnetList.innerHTML = '';

  if (magnets.length === 0) {
    const empty = document.createElement('p');
    empty.className = 'empty-magnet';
    empty.textContent = '暂无可用磁力链接';
    detailMagnetList.appendChild(empty);
  } else {
    magnets.forEach((magnet) => {
      const row = document.createElement('div');
      row.className = 'magnet-item';

      const size = document.createElement('span');
      size.className = 'magnet-size';
      size.textContent = magnet.size || '-';

      const link = document.createElement('span');
      link.className = 'magnet-link';
      link.textContent = magnet.link;
      link.title = magnet.link;

      const copyBtn = document.createElement('button');
      copyBtn.type = 'button';
      copyBtn.className = 'btn-secondary btn-xs';
      copyBtn.innerHTML = `${ICONS.copy}<span>复制</span>`;
      copyBtn.addEventListener('click', async () => {
        const ok = await copyText(magnet.link);
        if (ok) {
          copyBtn.innerHTML = `${ICONS.check}<span>已复制</span>`;
          setTimeout(() => {
            copyBtn.innerHTML = `${ICONS.copy}<span>复制</span>`;
          }, 1400);
        }
      });

      const openBtn = document.createElement('button');
      openBtn.type = 'button';
      openBtn.className = 'btn-secondary btn-xs';
      openBtn.innerHTML = `${ICONS.external}<span>打开</span>`;
      openBtn.addEventListener('click', () => openMagnet(magnet.link));

      row.append(size, link, copyBtn);
      if (isDownloaderConfigured()) {
        const pushBtn = document.createElement('button');
        pushBtn.type = 'button';
        pushBtn.className = 'btn-accent btn-xs';
        pushBtn.innerHTML = `${ICONS.send}<span>推送</span>`;
        pushBtn.addEventListener('click', () => pushMagnetsToDownloader([magnet.link], [item]));
        row.appendChild(pushBtn);
      }
      row.appendChild(openBtn);
      detailMagnetList.appendChild(row);
    });
  }

  copyDetailFirstButton.disabled = magnets.length === 0;
  pushDetailFirstButton.disabled = magnets.length === 0;
  copyDetailAllButton.disabled = magnets.length === 0;
  openDetailFirstButton.disabled = magnets.length === 0;
  syncDetailFlagButtons(item);

  detailModal.classList.add('open');
  detailModal.setAttribute('aria-hidden', 'false');
}

function syncDetailFlagButtons(item) {
  if (!item) return;
  detailFavBtn.classList.toggle('is-active', Boolean(item.favorite));
  detailFavIcon.innerHTML = item.favorite ? ICONS.starFilled : ICONS.star;
  detailFavText.textContent = item.favorite ? '已收藏' : '收藏';
  detailWatchedBtn.classList.toggle('is-watched', Boolean(item.watched));
  detailWatchedText.textContent = item.watched ? '已看过' : '标已看';
}

function closeDetailModal() {
  detailModal.classList.remove('open');
  detailModal.setAttribute('aria-hidden', 'true');
  activeDetailItem = null;
  activeDetailIndex = -1;
}

detailPrevBtn.addEventListener('click', () => openDetailByIndex(activeDetailIndex - 1));
detailNextBtn.addEventListener('click', () => openDetailByIndex(activeDetailIndex + 1));
modalBackdrop.addEventListener('click', closeDetailModal);
closeDetailModalButton.addEventListener('click', closeDetailModal);

detailFavBtn.addEventListener('click', () => {
  if (activeDetailItem) toggleFilmFlag(activeDetailItem, 'favorite');
});
detailWatchedBtn.addEventListener('click', () => {
  if (activeDetailItem) toggleFilmFlag(activeDetailItem, 'watched');
});
detailDeleteBtn.addEventListener('click', () => {
  if (activeDetailItem) openDeleteConfirm([activeDetailItem.title]);
});

copyDetailFirstButton.addEventListener('click', () => {
  const first = activeDetailItem?.magnetLinks?.[0]?.link || '';
  if (first) copyText(first);
});
pushDetailFirstButton.addEventListener('click', () => {
  const first = activeDetailItem?.magnetLinks?.[0]?.link || '';
  if (first) pushMagnetsToDownloader([first], [activeDetailItem]);
});
copyDetailAllButton.addEventListener('click', () => {
  const all = (activeDetailItem?.magnetLinks || []).map((m) => m.link).join('\n');
  if (all) copyText(all, `已复制全部 ${activeDetailItem.magnetLinks.length} 条磁力`);
});
openDetailFirstButton.addEventListener('click', () => {
  const first = activeDetailItem?.magnetLinks?.[0]?.link || '';
  if (first) openMagnet(first);
});

/* ═══ P1: Film Flags (Favorite / Watched), Multi-Select, Delete & Downloader RPC ═══ */
function renderCardStateBadges(container, item) {
  container.innerHTML = '';
  if (item.watched) {
    const pill = document.createElement('span');
    pill.className = 'card-state-pill';
    pill.textContent = '已看';
    container.appendChild(pill);
  }
  if (item.downloaded) {
    const pill = document.createElement('span');
    pill.className = 'card-state-pill pushed';
    pill.textContent = '已推';
    container.appendChild(pill);
  }
}

function syncCardFlagsInPlace(item) {
  for (const el of resultsList.children) {
    if (el.dataset.filmTitle !== item.title) continue;
    const favBtn = el.querySelector('.card-fav-btn, .row-fav-btn');
    if (favBtn) {
      favBtn.classList.toggle('is-active', Boolean(item.favorite));
      favBtn.title = item.favorite ? '取消收藏' : '加入收藏';
      favBtn.innerHTML = item.favorite ? ICONS.starFilled : ICONS.star;
    }
    const badges = el.querySelector('.card-state-group');
    if (badges) renderCardStateBadges(badges, item);
  }
}

async function toggleFilmFlag(item, field) {
  const dir = resultDirInput.value.trim() || getValue('output');
  const nextVal = !item[field];
  item[field] = nextVal;
  updateScopeCounts();
  if (activeDetailItem && activeDetailItem.title === item.title) {
    syncDetailFlagButtons(item);
  }
  const scopeAffected =
    (activeScope === 'favorite' && field === 'favorite') ||
    (activeScope === 'watched' && field === 'watched');
  if (scopeAffected) {
    renderResults({ minRendered: renderedCount, preserveScroll: true });
  } else {
    syncCardFlagsInPlace(item);
  }
  if (dir) {
    const payload = {
      targetPath: dir,
      title: item.title,
      favorite: field === 'favorite' ? nextVal : null,
      watched: field === 'watched' ? nextVal : null,
      downloaded: field === 'downloaded' ? nextVal : null,
    };
    const res = await window.javLauncher.updateFilmState(payload);
    if (!res.ok) {
      item[field] = !nextVal;
      updateScopeCounts();
      if (activeDetailItem && activeDetailItem.title === item.title) {
        syncDetailFlagButtons(item);
      }
      if (scopeAffected) {
        renderResults({ minRendered: renderedCount, preserveScroll: true });
      } else {
        syncCardFlagsInPlace(item);
      }
      showToast(res.error || '保存状态失败', res.alreadyRunning ? 'warn' : 'error');
      return;
    }
  }
  if (field === 'favorite') {
    showToast(nextVal ? `已收藏 ${item.code || item.title}` : '已取消收藏', 'info');
  } else if (field === 'watched') {
    showToast(nextVal ? '已标记为看过' : '已取消已看标记', 'info');
  }
}

function setSelectMode(enabled) {
  isSelectMode = Boolean(enabled);
  if (!isSelectMode) selectedTitles.clear();
  views.library.classList.toggle('select-mode-active', isSelectMode);
  updateBatchBar();
  renderResults();
}

function toggleSelectItem(item, el) {
  if (selectedTitles.has(item.title)) {
    selectedTitles.delete(item.title);
    el?.classList.remove('is-selected');
  } else {
    selectedTitles.add(item.title);
    el?.classList.add('is-selected');
  }
  updateBatchBar();
}

function updateBatchBar() {
  batchActionBar.hidden = !isSelectMode;
  const count = selectedTitles.size;
  batchSelectedCount.textContent = `已选 ${count} 部`;
  const disabled = count === 0;
  batchCopyBtn.disabled = disabled;
  batchExportBtn.disabled = disabled;
  batchPushBtn.disabled = disabled;
  batchDeleteBtn.disabled = disabled;
}

toggleSelectModeBtn.addEventListener('click', () => setSelectMode(!isSelectMode));
batchExitBtn.addEventListener('click', () => setSelectMode(false));
batchSelectAllBtn.addEventListener('click', () => {
  currentFiltered.forEach((item) => selectedTitles.add(item.title));
  renderResults();
});
batchClearSelBtn.addEventListener('click', () => {
  selectedTitles.clear();
  renderResults();
});

function getSelectedItems() {
  return currentFiltered.filter((item) => selectedTitles.has(item.title));
}

batchCopyBtn.addEventListener('click', () => {
  const magnets = getSelectedItems()
    .map((item) => largestMagnet(item)?.link)
    .filter(Boolean);
  if (magnets.length === 0) return showToast('已选影片均没有磁力链接', 'warn');
  copyText(magnets.join('\n'), `已复制 ${magnets.length} 条精选磁力`);
});

batchExportBtn.addEventListener('click', async () => {
  const items = getSelectedItems();
  const lines = [];
  let exportedCount = 0;
  items.forEach((item) => {
    if (!item.magnetLinks?.length) return;
    exportedCount += 1;
    const label = [item.code, ...(item.actress || [])].filter(Boolean).join(' - ') || item.title;
    lines.push(`# ${label}`);
    item.magnetLinks.forEach((m) => lines.push(m.link));
    lines.push('');
  });
  if (lines.length === 0) return showToast('已选影片没有可导出的磁力链接', 'warn');
  const saveResult = await window.javLauncher.saveFileDialog(`selected_${exportedCount}_magnets.txt`);
  if (!saveResult.ok) return;
  const writeResult = await window.javLauncher.writeFile(saveResult.filePath, lines.join('\n'));
  if (writeResult.ok) {
    showToast(`已导出 ${exportedCount} 部已选影片的磁力`, 'success');
  } else {
    showToast(writeResult.error || '导出失败', 'error');
  }
});

batchPushBtn.addEventListener('click', () => {
  const items = getSelectedItems();
  const magnets = items.map((item) => largestMagnet(item)?.link).filter(Boolean);
  if (magnets.length === 0) return showToast('已选影片均没有磁力链接', 'warn');
  pushMagnetsToDownloader(magnets, items);
});

batchDeleteBtn.addEventListener('click', () => {
  const titles = Array.from(selectedTitles);
  if (titles.length > 0) openDeleteConfirm(titles);
});

function openDeleteConfirm(titles) {
  pendingDeleteTitles = titles;
  deleteConfirmTitle.textContent =
    titles.length === 1 ? '确认删除这部影片？' : `确认删除已选的 ${titles.length} 部影片？`;
  deleteConfirmDesc.textContent =
    titles.length === 1
      ? `将从 filmData.json 中移除「${titles[0]}」。`
      : `将从当前片库的 filmData.json 中移除这 ${titles.length} 条记录。`;
  deleteConfirmModal.classList.add('open');
  deleteConfirmModal.setAttribute('aria-hidden', 'false');
}

function closeDeleteModal() {
  deleteConfirmModal.classList.remove('open');
  deleteConfirmModal.setAttribute('aria-hidden', 'true');
  pendingDeleteTitles = [];
}

closeDeleteModalBtn.addEventListener('click', closeDeleteModal);
cancelDeleteBtn.addEventListener('click', closeDeleteModal);
deleteConfirmBackdrop.addEventListener('click', closeDeleteModal);

confirmDeleteBtn.addEventListener('click', async () => {
  const titles = [...pendingDeleteTitles];
  const deletePosters = deletePostersCheckbox.checked;
  const targetPath = resultDirInput.value.trim() || getValue('output');
  closeDeleteModal();
  if (!targetPath || titles.length === 0) return;

  const res = await window.javLauncher.deleteFilms({ targetPath, titles, deletePosters });
  if (!res.ok) {
    showToast(res.error || '删除失败', 'error');
    return;
  }
  const removedSet = new Set(titles);
  resultItems = resultItems.filter((item) => !removedSet.has(item.title));
  titles.forEach((t) => selectedTitles.delete(t));
  if (activeDetailItem && removedSet.has(activeDetailItem.title)) {
    closeDetailModal();
  }
  buildActressFilter();
  updateScopeCounts();
  updateDashboard();
  renderResults();
  showToast(res.message || `已删除 ${titles.length} 部影片`, 'success');
});

/* Downloader RPC Settings & Push */
function applyDlKindUI(kind) {
  const isAria2 = kind === 'aria2';
  dlKindButtons.forEach((btn) => btn.classList.toggle('active', btn.dataset.dlKind === kind));
  dlQbAuthRow.hidden = isAria2;
  dlCategoryField.hidden = isAria2;
  dlAriaTokenRow.hidden = !isAria2;
  dlUrlInput.placeholder = isAria2 ? 'http://127.0.0.1:6800/jsonrpc' : 'http://127.0.0.1:8080';
}

function readDownloaderForm() {
  const activeBtn = Array.from(dlKindButtons).find((btn) => btn.classList.contains('active'));
  return {
    kind: activeBtn?.dataset.dlKind === 'aria2' ? 'aria2' : 'qbittorrent',
    url: dlUrlInput.value.trim(),
    username: dlUsernameInput.value.trim(),
    password: dlPasswordInput.value,
    token: dlTokenInput.value.trim(),
    savePath: dlSavePathInput.value.trim(),
    category: dlCategoryInput.value.trim(),
  };
}

function openDownloaderModal() {
  applyDlKindUI(downloaderConfig.kind || 'qbittorrent');
  dlUrlInput.value = downloaderConfig.url || '';
  dlUsernameInput.value = downloaderConfig.username || '';
  dlPasswordInput.value = downloaderConfig.password || '';
  dlTokenInput.value = downloaderConfig.token || '';
  dlSavePathInput.value = downloaderConfig.savePath || '';
  dlCategoryInput.value = downloaderConfig.category || '';
  dlTestStatus.hidden = true;
  downloaderModal.classList.add('open');
  downloaderModal.setAttribute('aria-hidden', 'false');
}

function closeDownloaderModal() {
  downloaderModal.classList.remove('open');
  downloaderModal.setAttribute('aria-hidden', 'true');
}

downloaderBtn.addEventListener('click', openDownloaderModal);
closeDownloaderModalBtn.addEventListener('click', closeDownloaderModal);
cancelDownloaderBtn.addEventListener('click', closeDownloaderModal);
downloaderBackdrop.addEventListener('click', closeDownloaderModal);
dlKindButtons.forEach((btn) => {
  btn.addEventListener('click', () => {
    applyDlKindUI(btn.dataset.dlKind);
    dlTestStatus.hidden = true;
  });
});

testDownloaderBtn.addEventListener('click', async () => {
  const cfg = readDownloaderForm();
  dlTestStatus.hidden = false;
  dlTestStatus.className = 'dl-test-status';
  dlTestStatus.textContent = '正在测试连接...';
  testDownloaderBtn.disabled = true;
  const res = await window.javLauncher.testDownloader(cfg);
  testDownloaderBtn.disabled = false;
  if (res.ok) {
    dlTestStatus.className = 'dl-test-status ok';
    dlTestStatus.textContent = res.message || '连接成功';
  } else {
    dlTestStatus.className = 'dl-test-status err';
    dlTestStatus.textContent = res.error || '连接失败';
  }
});

saveDownloaderBtn.addEventListener('click', async () => {
  const cfg = readDownloaderForm();
  downloaderConfig = cfg;
  syncDownloaderIndicator();
  const res = await window.javLauncher.saveDownloaderConfig(cfg);
  if (res.ok) {
    closeDownloaderModal();
    renderResults();
    showToast('已保存下载器推送配置', 'success');
  } else {
    showToast(res.error || '保存配置失败', 'error');
  }
});

async function pushMagnetsToDownloader(magnets, relatedItems = []) {
  if (!isDownloaderConfigured()) {
    openDownloaderModal();
    showToast('请先配置 qBittorrent 或 Aria2 服务地址', 'info');
    return;
  }
  const res = await window.javLauncher.pushToDownloader({
    config: downloaderConfig,
    magnets,
  });
  if (res.ok) {
    showToast(res.message || `已推送 ${magnets.length} 条磁力`, 'success');
    appendLog('open', res.message || `已推送 ${magnets.length} 条磁力`, new Date().toLocaleTimeString());
    const dir = resultDirInput.value.trim() || getValue('output');
    if (dir && relatedItems.length > 0) {
      for (const item of relatedItems) {
        if (!item.downloaded) {
          item.downloaded = true;
          syncCardFlagsInPlace(item);
          window.javLauncher
            .updateFilmState({ targetPath: dir, title: item.title, favorite: null, watched: null, downloaded: true })
            .catch(() => {});
        }
      }
    }
  } else {
    showToast(res.error || '推送下载器失败', 'error');
    appendLog('error', res.error || '推送下载器失败', new Date().toLocaleTimeString());
  }
}

detailPoster.addEventListener('click', () => {
  if (!activeDetailItem?.imageUrl) return;
  lightboxImg.src = activeDetailItem.imageUrl;
  posterLightbox.classList.add('open');
  posterLightbox.setAttribute('aria-hidden', 'false');
});

function closeLightbox() {
  posterLightbox.classList.remove('open');
  posterLightbox.setAttribute('aria-hidden', 'true');
}
closeLightboxBtn.addEventListener('click', closeLightbox);
posterLightbox.addEventListener('click', (event) => {
  if (event.target === posterLightbox) closeLightbox();
});

/* Keyboard Shortcuts */
document.addEventListener('keydown', (event) => {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault();
    switchView('library');
    resultSearchInput.focus();
    resultSearchInput.select();
    return;
  }

  if (event.key === 'Escape') {
    if (posterLightbox.classList.contains('open')) return closeLightbox();
    if (deleteConfirmModal.classList.contains('open')) return closeDeleteModal();
    if (downloaderModal.classList.contains('open')) return closeDownloaderModal();
    if (detailModal.classList.contains('open')) return closeDetailModal();
    if (logDrawerWrap.classList.contains('open')) return closeLogDrawer();
    if (!recentDirsMenu.hidden) {
      recentDirsMenu.hidden = true;
      return;
    }
    if (isSelectMode) return setSelectMode(false);
    return;
  }

  if (detailModal.classList.contains('open') && !posterLightbox.classList.contains('open')) {
    if (event.key === 'ArrowLeft' && activeDetailIndex > 0) {
      event.preventDefault();
      openDetailByIndex(activeDetailIndex - 1);
    } else if (event.key === 'ArrowRight' && activeDetailIndex < currentFiltered.length - 1) {
      event.preventDefault();
      openDetailByIndex(activeDetailIndex + 1);
    }
  }
});

/* ═══ Clipboard & External Open ═══ */
async function copyText(text, successToast = '已复制到剪贴板') {
  const result = await window.javLauncher.copyText(text);
  appendLog(result.ok ? 'copy' : 'error', result.ok ? successToast : result.error, new Date().toLocaleTimeString());
  showToast(result.ok ? successToast : result.error || '复制失败', result.ok ? 'success' : 'error');
  return Boolean(result.ok);
}

async function openMagnet(link) {
  const result = await window.javLauncher.openExternal(link);
  appendLog(
    result.ok ? 'open' : 'error',
    result.ok ? '已调用系统下载器' : result.error,
    new Date().toLocaleTimeString(),
  );
  showToast(result.ok ? '已调用系统下载器' : result.error || '调用失败', result.ok ? 'success' : 'error');
}

/* ═══ Logging & Telemetry ═══ */
function updateSheetSubtitle() {
  sheetStatusText.textContent = `${currentRunLabel} · 共 ${logEntries.length} 条记录`;
}

function appendLog(type, message, timestamp) {
  const normalized = String(message)
    .replace(/\u001b\[[0-9;]*m/g, '')
    .replace(/\r/g, '');
  const entry = {
    type,
    message: normalized,
    timestamp: timestamp || new Date().toLocaleTimeString(),
  };
  logEntries.push(entry);
  updateStatsFromLog(entry);
  updateSheetSubtitle();
  renderLogs();
}

function getLogLineClass(entry) {
  if (entry.type === 'stderr' || entry.type === 'error') return 'log-line-error';
  if (entry.type === 'warn' || /warn|警告|WARN/i.test(entry.message)) return 'log-line-warn';
  if (entry.type === 'command') return 'log-line-command';
  if (/error|失败|错误|ERROR/i.test(entry.message)) return 'log-line-error';
  if (/success|完成|已抓取|成功/i.test(entry.message)) return 'log-line-success';
  if (entry.type === 'copy' || entry.type === 'open') return 'log-line-copy';
  return 'log-line-info';
}

function logBadgeLabel(entry) {
  switch (entry.type) {
    case 'error':
    case 'stderr':
      return 'ERR';
    case 'warn':
      return 'WARN';
    case 'command':
      return 'CMD';
    case 'success':
      return 'OK';
    case 'copy':
      return 'COPY';
    case 'open':
      return 'OPEN';
    case 'closed':
      return 'DONE';
    case 'stopped':
      return 'STOP';
    default:
      return 'INFO';
  }
}

function renderLogs() {
  const visible = logEntries.filter((entry) => {
    if (activeLogFilter === 'error') {
      return entry.type === 'stderr' || entry.type === 'error' || (entry.type !== 'warn' && /error|失败|错误/i.test(entry.message));
    }
    if (activeLogFilter === 'warn') {
      return entry.type === 'warn' || /warn|警告/i.test(entry.message);
    }
    if (activeLogFilter === 'success') {
      return entry.type === 'success' || entry.type === 'closed' || /success|完成|已抓取|成功/i.test(entry.message);
    }
    return true;
  });

  logOutput.innerHTML = '';
  if (visible.length === 0) {
    const empty = document.createElement('span');
    empty.className = 'log-line log-line-timestamp';
    empty.textContent =
      logEntries.length === 0
        ? '暂无日志 · 启动抓取或更新防屏蔽地址后会在此显示实时记录。'
        : '当前过滤条件下没有日志。';
    logOutput.appendChild(empty);
    return;
  }

  const fragment = document.createDocumentFragment();
  for (const entry of visible) {
    const line = document.createElement('span');
    line.className = `log-line ${getLogLineClass(entry)}`;
    const ts = document.createElement('span');
    ts.className = 'log-line-timestamp';
    ts.textContent = `[${entry.timestamp}] `;
    const badge = document.createElement('span');
    badge.className = 'log-badge';
    badge.textContent = logBadgeLabel(entry);
    line.append(ts, badge, document.createTextNode(entry.message));
    fragment.appendChild(line);
  }
  logOutput.appendChild(fragment);
  logOutput.scrollTop = logOutput.scrollHeight;
}

logFilterButtons.forEach((button) => {
  button.addEventListener('click', () => {
    activeLogFilter = button.dataset.filter;
    logFilterButtons.forEach((item) => item.classList.toggle('active', item === button));
    renderLogs();
  });
});

copyAllLogsBtn.addEventListener('click', () => {
  if (logEntries.length === 0) return showToast('当前没有可复制的日志', 'warn');
  const text = logEntries.map((e) => `[${e.timestamp}] ${e.type.toUpperCase()}: ${e.message}`).join('\n');
  copyText(text, '已复制全部日志');
});

clearLogButton.addEventListener('click', () => {
  logEntries = [];
  stats.errors = 0;
  updateSheetSubtitle();
  renderLogs();
  updateDashboard();
  showToast('已清空日志', 'info');
});

function updateStatsFromLog(entry) {
  const message = entry.message;
  if (
    entry.type === 'stderr' ||
    entry.type === 'error' ||
    (entry.type !== 'warn' && /失败|错误|ERROR/i.test(message))
  ) {
    stats.errors += 1;
  }
  if (!stats.hasStructuredProgress) {
    const targetMatch = message.match(/目标抓取数量:\s*(\d+)/);
    if (targetMatch) stats.target = Number(targetMatch[1]) || stats.target;
    const successMatches = message.match(/已抓取|已处理:/g);
    if (successMatches) stats.success += successMatches.length;
  }
  updateDashboard();
}

function updateDashboard(visibleCount = null) {
  const totalResults = resultItems.length;
  const totalMagnets = resultItems.reduce((sum, item) => sum + (item.magnetLinks?.length || 0), 0);
  resultCount.textContent = String(visibleCount ?? totalResults);
  magnetCount.textContent = String(totalMagnets);

  const errorTotal = Math.max(stats.errors, stats.failed || 0);
  navErrorBadge.textContent = String(errorTotal);
  navErrorBadge.hidden = errorTotal === 0;

  const target = stats.target || 0;
  const completed = stats.success || 0;
  const skipped = stats.skipped || 0;
  let percent = 0;
  let shortProgress = '';
  let indeterminate = false;

  if (isJobRunning) {
    if (target > 0) {
      percent = Math.min(100, Math.round((completed / target) * 100));
      shortProgress = `${Math.min(completed, target)}/${target}`;
    } else {
      indeterminate = true;
      percent = completed > 0 ? 100 : 18;
      shortProgress = `已采 ${completed}`;
    }
  } else if (completed > 0 || skipped > 0) {
    percent = target > 0 ? Math.min(100, Math.round((completed / target) * 100)) : 100;
    shortProgress = target > 0 ? `${Math.min(completed, target)}/${target}` : `${completed} 部`;
  }

  statusSub.textContent = shortProgress;
  statusSub.hidden = !isJobRunning || !shortProgress;

  progressBar.classList.toggle('is-indeterminate', indeterminate);
  ribbonProgressBar.classList.toggle('is-indeterminate', indeterminate);
  progressBar.style.width = `${percent}%`;
  ribbonProgressBar.style.width = `${percent}%`;

  const etaText = isJobRunning ? formatEta(stats.etaSecs) : '';
  if (!isJobRunning && target === 0 && completed === 0 && skipped > 0) {
    progressLabel.textContent = `全部已存在 (${skipped} 跳过)`;
  } else {
    progressLabel.textContent =
      target > 0 ? `${Math.min(completed, target)} / ${target} (${percent}%)` : `${completed} 部`;
  }
  metricSaved.textContent = String(completed);
  metricSkipped.textContent = String(skipped);
  metricFailed.textContent = String(errorTotal);
  metricEtaWrap.hidden = !etaText;
  if (etaText) metricEta.textContent = etaText;

  const parts = [`已写入 ${completed} 部`];
  if (skipped > 0) parts.push(`已跳过 ${skipped}`);
  if (errorTotal > 0) parts.push(`错误 ${errorTotal}`);
  if (etaText) parts.push(`剩余 ${etaText}`);
  liveStatsText.textContent = parts.join(' · ');

  const ribbonParts = [
    target > 0 ? `已入库 ${Math.min(completed, target)} / ${target} (${percent}%)` : `已入库 ${completed} 部`,
  ];
  if (skipped > 0) ribbonParts.push(`跳过 ${skipped}`);
  if (etaText) ribbonParts.push(etaText);
  ribbonMeta.textContent = ribbonParts.join(' · ');
}
