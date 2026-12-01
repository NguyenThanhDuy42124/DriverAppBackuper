use super::*;

pub const EM_SETSEL: u32 = 0x00B1;
pub const EM_REPLACESEL: u32 = 0x00C2;
pub const EM_SETCUEBANNER: u32 = 0x1501;
pub const ES_PASSWORD_U: u32 = 0x0020;
pub const SS_NOPREFIX_U: u32 = 0x0080;
pub const SS_ENDELLIPSIS_U: u32 = 0x4000;
pub const LVM_SETCOLUMNW_U: u32 = 0x1060;
pub const LVM_SETCOLUMNWIDTH_U: u32 = 0x101E;
pub const LVM_GETITEMSTATE_U: u32 = 0x102C;
pub const DT_NOPREFIX_U: u32 = 0x0800;
pub const WM_DPICHANGED_U: u32 = 0x02E0;
pub const WM_APP_EVENT: u32 = WM_APP + 10;
pub const WM_APP_REFRESH_DRIVERS: u32 = WM_APP + 11;
pub const BST_CHECKED_U: usize = 1;
pub const BST_UNCHECKED_U: usize = 0;

pub const ODS_SELECTED_U: u32 = 0x0001;
pub const ODS_DISABLED_U: u32 = 0x0004;
pub const ODS_FOCUS_U: u32 = 0x0010;

pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

pub const COL_BG_WINDOW: u32 = rgb(245, 246, 248);
pub const COL_BG_SURFACE: u32 = rgb(255, 255, 255);
pub const COL_BG_SUBTLE: u32 = rgb(239, 243, 248);
pub const COL_BORDER: u32 = rgb(216, 222, 233);
pub const COL_BORDER_BTN: u32 = rgb(203, 213, 225);
pub const COL_INK: u32 = rgb(17, 24, 39);
pub const COL_MUTED: u32 = rgb(71, 85, 105);

pub const COL_ACCENT: u32 = rgb(15, 92, 214);
pub const COL_ACCENT_PRESS: u32 = rgb(9, 61, 148);
pub const COL_BTN_PRESS: u32 = rgb(226, 232, 240);
pub const COL_DISABLED_BG: u32 = rgb(226, 232, 240);
pub const COL_DISABLED_FG: u32 = rgb(100, 116, 139);

pub const COL_READY_BG: u32 = rgb(230, 244, 234);
pub const COL_READY_BD: u32 = rgb(168, 218, 181);
pub const COL_READY_FG: u32 = rgb(19, 115, 51);

pub const COL_INFO_BG: u32 = rgb(232, 240, 254);
pub const COL_INFO_BD: u32 = rgb(168, 199, 250);
pub const COL_INFO_FG: u32 = rgb(23, 78, 166);

pub const COL_WARN_BG: u32 = rgb(254, 243, 199);
pub const COL_WARN_BD: u32 = rgb(252, 211, 77);
pub const COL_WARN_FG: u32 = rgb(146, 64, 14);

pub const COL_ERR_BG: u32 = rgb(254, 226, 226);
pub const COL_ERR_BD: u32 = rgb(252, 165, 165);
pub const COL_ERR_FG: u32 = rgb(153, 27, 27);

// Control IDs
pub const IDC_TOP_BADGE: i32 = 91;
pub const IDC_LBL_SYS: i32 = 90;
pub const IDC_COMBO_LANG: i32 = 101;
pub const IDC_COMBO_MODE: i32 = 102;
pub const IDC_BTN_ADMIN: i32 = 103;
pub const IDC_BTN_OPEN_OUTPUT: i32 = 104;
pub const IDC_TAB_MAIN: i32 = 105;

// Overview Home / Backup Wizard / Opened Backup / WinPE
pub const IDC_OV_TITLE: i32 = 200;
pub const IDC_OV_SUBTITLE: i32 = 201;
pub const IDC_OV_HOME_BK_TITLE: i32 = 202;
pub const IDC_OV_HOME_BK_DESC: i32 = 203;
pub const IDC_OV_HOME_BTN_BACKUP: i32 = 204;
pub const IDC_OV_HOME_RS_TITLE: i32 = 205;
pub const IDC_OV_HOME_RS_DESC: i32 = 206;
pub const IDC_OV_HOME_BTN_RESTORE: i32 = 207;
pub const IDC_OV_HOME_PE_DESC: i32 = 208;
pub const IDC_OV_HOME_BTN_WINPE: i32 = 209;
pub const IDC_OV_HOME_STATE_NOTE: i32 = 210;

// Backup Wizard Steps
pub const IDC_OV_STEP_BAR: i32 = 211;
pub const IDC_OV_WZ_STEP1_LBL: i32 = 212;
pub const IDC_OV_WZ_COMBO_DRIVE: i32 = 213;
pub const IDC_OV_WZ_EDIT_DEST: i32 = 214;
pub const IDC_OV_WZ_BTN_PICK_DEST: i32 = 215;
pub const IDC_OV_WZ_DRIVE_HELP: i32 = 216;
pub const IDC_OV_CHK_DRV: i32 = 217;
pub const IDC_OV_CHK_NET: i32 = 218;
pub const IDC_OV_CHK_APPS: i32 = 219;
pub const IDC_OV_CHK_APPDATA: i32 = 220;
pub const IDC_OV_CHK_PATH: i32 = 221;
pub const IDC_OV_WZ_CONTENT_HELP: i32 = 222;
pub const IDC_OV_WZ_REVIEW_EDIT: i32 = 223;
pub const IDC_OV_WZ_BTN_BACK: i32 = 224;
pub const IDC_OV_WZ_BTN_NEXT: i32 = 225;
pub const IDC_OV_WZ_BTN_HOME: i32 = 226;

// Opened Backup Summary View
pub const IDC_OV_OP_PATH_LBL: i32 = 227;
pub const IDC_OV_OP_BTN_CHANGE: i32 = 228;
pub const IDC_OV_OP_BTN_HOME: i32 = 229;
pub const IDC_OV_OP_LIST: i32 = 230;
pub const IDC_OV_OP_HELP: i32 = 231;
pub const IDC_OV_OP_BTN_START: i32 = 232;
pub const IDC_OV_OP_BTN_GO_DRV: i32 = 233;
pub const IDC_OV_OP_BTN_GO_APP: i32 = 234;
pub const IDC_OV_OP_BTN_GO_APPDATA: i32 = 235;
pub const IDC_OV_OP_BTN_GO_PATH: i32 = 236;
pub const IDC_OV_CHK_VAULT: i32 = 237;
pub const IDC_OV_BTN_CFG_VAULT: i32 = 238;
pub const IDC_OV_OP_BTN_OPEN_VAULT: i32 = 239;

// WinPE View
pub const IDC_OV_PE_ALERT: i32 = 240;
pub const IDC_OV_PE_BTN_RESCAN_EMPTY: i32 = 241;
pub const IDC_OV_PE_BTN_DRVLOAD_EMPTY: i32 = 242;
pub const IDC_OV_PE_LBL_PART: i32 = 243;
pub const IDC_OV_PE_COMBO_PART: i32 = 244;
pub const IDC_OV_PE_BTN_RESCAN: i32 = 245;
pub const IDC_OV_PE_LBL_PROFILE: i32 = 246;
pub const IDC_OV_PE_COMBO_PROFILE: i32 = 247;
pub const IDC_OV_PE_LBL_USB: i32 = 248;
pub const IDC_OV_PE_COMBO_USB: i32 = 249;
pub const IDC_OV_PE_BTN_PICK_USB: i32 = 250;
pub const IDC_OV_PE_PAIR_BANNER: i32 = 251;
pub const IDC_OV_PE_BTN_EXP_DRV: i32 = 252;
pub const IDC_OV_PE_BTN_ADD_DRV: i32 = 253;
pub const IDC_OV_PE_BTN_EXP_CFG: i32 = 254;
pub const IDC_OV_PE_BTN_DRVLOAD: i32 = 255;
pub const IDC_OV_PE_HELP: i32 = 256;
pub const IDC_OV_PE_BTN_BACK_WIN: i32 = 257;

// Driver tab
pub const IDC_DRV_EDIT_SEARCH: i32 = 301;
pub const IDC_DRV_COMBO_FILTER: i32 = 302;
pub const IDC_DRV_BTN_SCAN: i32 = 303;
pub const IDC_DRV_BTN_SEL_ALL: i32 = 304;
pub const IDC_DRV_BTN_UNSEL: i32 = 305;
pub const IDC_DRV_BTN_RESTORE: i32 = 306;
pub const IDC_DRV_BTN_BACKUP_SEL: i32 = 307;
pub const IDC_DRV_COMBO_SCOPE: i32 = 308;
pub const IDC_DRV_BTN_USB_REPORT: i32 = 309;
pub const IDC_DRV_BTN_CATALOG: i32 = 310;
pub const IDC_DRV_BTN_DRVLOAD: i32 = 311;
pub const IDC_DRV_LIST: i32 = 313;
pub const IDC_DRV_DETAIL: i32 = 314;
pub const IDC_DRV_LBL_SEL_COUNT: i32 = 315;
pub const IDC_DRV_BTN_SDIO: i32 = 316;

// App tab
pub const IDC_APP_EDIT_SEARCH: i32 = 401;
pub const IDC_APP_COMBO_SRC: i32 = 402;
pub const IDC_APP_COMBO_STATUS: i32 = 403;
pub const IDC_APP_BTN_LOAD: i32 = 404;
pub const IDC_APP_BTN_OPEN_BK: i32 = 405;
pub const IDC_APP_BTN_SAVE: i32 = 406;
pub const IDC_APP_BTN_SEL_ALL: i32 = 407;
pub const IDC_APP_BTN_UNSEL: i32 = 408;
pub const IDC_APP_LBL_ONLINE: i32 = 409;
pub const IDC_APP_EDIT_SCOOP_Q: i32 = 410;
pub const IDC_APP_BTN_SCOOP_SEARCH: i32 = 411;
pub const IDC_APP_COMBO_SCOOP_PICK: i32 = 412;
pub const IDC_APP_BTN_SCOOP_DL: i32 = 413;
pub const IDC_APP_LBL_DL_DIR: i32 = 414;
pub const IDC_APP_EDIT_INSTALL_DIR: i32 = 415;
pub const IDC_APP_BTN_PICK_INST_DIR: i32 = 416;
pub const IDC_APP_BTN_RESTORE: i32 = 417;
pub const IDC_APP_BTN_CHECK_CLI: i32 = 418;
pub const IDC_APP_BTN_FIX_CLI: i32 = 419;
pub const IDC_APP_LIST: i32 = 420;
pub const IDC_APP_DETAIL: i32 = 421;

// App Data tab
pub const IDC_AD_BTN_SCAN_LIVE: i32 = 452;
pub const IDC_AD_BTN_SCAN_WINPE: i32 = 453;
pub const IDC_AD_BTN_ADD_FILE: i32 = 454;
pub const IDC_AD_BTN_ADD_FOLDER: i32 = 455;
pub const IDC_AD_BTN_OPEN_MANIFEST: i32 = 456;
pub const IDC_AD_BTN_SEL_ALL: i32 = 457;
pub const IDC_AD_BTN_UNSEL: i32 = 458;
pub const IDC_AD_BTN_BACKUP: i32 = 459;
pub const IDC_AD_BTN_RESTORE: i32 = 460;
pub const IDC_AD_LIST: i32 = 461;
pub const IDC_AD_DETAIL: i32 = 462;
pub const IDC_AD_BTN_ADD_ZALO: i32 = 463;
pub const IDC_AD_BTN_VAULT: i32 = 464;

// PATH tab
pub const IDC_PATH_COMBO_SCOPE: i32 = 501;
pub const IDC_PATH_BTN_LOAD: i32 = 502;
pub const IDC_PATH_BTN_BACKUP: i32 = 503;
pub const IDC_PATH_BTN_OPEN_BK: i32 = 504;
pub const IDC_PATH_EDIT_SELECTED: i32 = 505;
pub const IDC_PATH_BTN_APPLY_EDIT: i32 = 506;
pub const IDC_PATH_BTN_SUGGEST: i32 = 507;
pub const IDC_PATH_CHK_SYS_CONFIRM: i32 = 508;
pub const IDC_PATH_BTN_MERGE: i32 = 509;
pub const IDC_PATH_BTN_UNDO: i32 = 510;
pub const IDC_PATH_LIST: i32 = 512;
pub const IDC_PATH_DETAIL: i32 = 513;

// Footer
pub const IDC_FOOTER_BADGE: i32 = 600;
pub const IDC_FOOTER_STATUS: i32 = 601;
pub const IDC_FOOTER_PROGRESS: i32 = 602;
pub const IDC_FOOTER_BTN_RETRY: i32 = 603;
pub const IDC_FOOTER_BTN_TOGGLE: i32 = 604;
pub const IDC_FOOTER_LOG: i32 = 605;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Vi,
    En,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusTone {
    Ready,
    Info,
    Warn,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnRole {
    Primary,
    Secondary,
    Subtle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OverviewView {
    Home,
    BackupStep1,
    BackupStep2,
    BackupStep3,
    OpenedBackup,
}

#[derive(Clone)]
pub enum RetryAction {
    ScanDrives,
    ScanDrivers,
    LoadApps,
    SearchScoop(String),
    FullBackup(FullBackupRequest),
    DismExport { root: String, out_dir: String },
}

#[derive(Clone)]
pub struct CardBox {
    pub rect: RECT,
    pub bg: u32,
    pub border: u32,
}

#[derive(Clone)]
pub struct DriverRowItem {
    pub published_inf: String,
    pub original_inf: String,
    pub device_or_pkg_name: String,
    pub provider_name: String,
    pub manufacturer: String,
    pub version: String,
    pub date: String,
    pub signer_name: String,
    pub class_name: String,
    pub class_guid: String,
    pub status_text: String,
    pub group: Option<DriverPackageGroup>,
    pub is_third_party: bool,
    pub is_network: bool,
    pub is_problem: bool,
    pub has_missing_driver: bool,
    pub attached_to_device: bool,
    pub is_virtual_or_addon: bool,
    pub classification_reason: String,
    pub hardware_ids: Vec<String>,
    pub instance_ids: Vec<String>,
}

pub struct PreviewCliOpts {
    pub dpi_override: Option<i32>,
    pub win_w: i32,
    pub win_h: i32,
    pub tab: usize,
    pub mode_winpe: Option<bool>,
    pub lang: Option<Lang>,
    pub scenario: Option<String>,
}

pub fn parse_preview_cli_opts() -> PreviewCliOpts {
    let mut opts = PreviewCliOpts {
        dpi_override: None,
        win_w: 1120,
        win_h: 760,
        tab: 0,
        mode_winpe: None,
        lang: None,
        scenario: None,
    };
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--preview-dpi" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse::<i32>() {
                    if (96..=240).contains(&v) {
                        opts.dpi_override = Some(v);
                    }
                }
                i += 2;
            }
            "--preview-size" if i + 1 < args.len() => {
                if let Some((ws, hs)) = args[i + 1].split_once('x') {
                    if let (Ok(w), Ok(h)) = (ws.parse::<i32>(), hs.parse::<i32>()) {
                        opts.win_w = w.max(640);
                        opts.win_h = h.max(480);
                    }
                }
                i += 2;
            }
            "--preview-tab" if i + 1 < args.len() => {
                if let Ok(t) = args[i + 1].parse::<usize>() {
                    opts.tab = t.min(4);
                }
                i += 2;
            }
            "--preview-mode" if i + 1 < args.len() => {
                match args[i + 1].to_ascii_lowercase().as_str() {
                    "winpe" => opts.mode_winpe = Some(true),
                    "win" | "windows" => opts.mode_winpe = Some(false),
                    _ => {}
                }
                i += 2;
            }
            "--preview-lang" if i + 1 < args.len() => {
                match args[i + 1].to_ascii_lowercase().as_str() {
                    "en" => opts.lang = Some(Lang::En),
                    "vi" => opts.lang = Some(Lang::Vi),
                    _ => {}
                }
                i += 2;
            }
            "--preview-scenario" if i + 1 < args.len() => {
                opts.scenario = Some(args[i + 1].clone());
                i += 2;
            }
            _ => i += 1,
        }
    }
    opts
}

pub enum WorkerEvent {
    Log(String),
    Progress(u8, String),
    Error(String, Option<RetryAction>),
    SystemLoaded(SystemInfo),
    DrivesLoaded(Vec<WindowsPartitionInfo>, Vec<StorageDriveInfo>),
    DrvloadDone(String),
    DismDone(String),
    OfflineHivesDone(String),
    BundleCreated(String, String, bool),
    BundleInspected(Box<BundleInspectResult>),
    DriversLoaded(DriverScanSnapshot),
    DriverActionDone(String, Option<String>),
    AppsLoaded(Vec<AppEntry>, Option<String>, Option<String>),
    ScoopSearched(Vec<ScoopSearchEntry>),
    ScoopDownloaded(String, String, Option<String>),
    AppsRestored(Vec<AppEntry>, Vec<CliPathCheckItem>, String),
    CliChecked(Vec<CliPathCheckItem>, String),
    AppDataCandidatesLoaded(Vec<AppDataSourceCandidate>, String, String, String),
    AppDataBackupDone(String, Option<String>, bool),
    AppDataPreviewLoaded(Box<AppDataManifest>, Vec<AppDataRestorePreviewItem>),
    AppDataRestored(String),
    LivePathLoaded(PathBackupSnapshot),
    BackupPathLoaded(PathBackupSnapshot, Option<PathPreviewResult>),
    PathApplied(String, Option<String>),
}
