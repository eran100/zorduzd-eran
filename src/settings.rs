//! Loads the aircraft list shipped with the mod and the user's own settings.
//!
//! The shipped list sits next to DCS.exe and is replaced by every update. The user's file sits in
//! `BepInEx/config`, outside the mod folder, so an update never touches it. Its entries win.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Shipped list, next to DCS.exe. The plugin reads both files too, see `src/AircraftKeyMap.cs`.
pub const DEFAULTS_FILE: &str = "aircraft_defaults.cfg";
/// The user's file.
pub const USER_FILE: &str = "zorduzd-eran.cfg";

const USER_TEMPLATE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/user_settings_template.cfg"
));

#[derive(Default, serde::Deserialize)]
struct Ports {
    moza: Option<u16>,
    game: Option<u16>,
}

#[derive(Default, serde::Deserialize)]
struct CfgFile {
    #[serde(default)]
    ports: Ports,
    #[serde(default)]
    aircraft_mapping: HashMap<String, String>,
}

#[derive(Default)]
pub struct Settings {
    pub moza_port: Option<u16>,
    pub game_port: Option<u16>,
    /// Lowercased name or key -> MOZA aircraft ID.
    pub aircraft_mapping: HashMap<String, String>,
    pub info: Vec<String>,
    pub problems: Vec<String>,
}

/// `BepInEx/config/zorduzd-eran.cfg` for a normal install, otherwise next to DCS.exe.
pub fn user_file_path(exe_dir: &Path) -> PathBuf {
    exe_dir
        .ancestors()
        .find(|dir| {
            dir.file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("BepInEx"))
        })
        .map(|dir| dir.join("config"))
        .unwrap_or_else(|| exe_dir.to_path_buf())
        .join(USER_FILE)
}

fn read(path: &Path) -> Result<CfgFile, String> {
    let contents = std::fs::read_to_string(path)
        .map_err(|e| format!("could not read {}: {e}", path.display()))?;
    // Notepad can save a byte order mark, which the TOML parser may reject.
    toml::from_str(contents.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("{} is ignored, it has an error: {e}", path.display()))
}

fn create_user_file(path: &Path) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, USER_TEMPLATE)
}

pub fn load(exe_dir: &Path) -> Settings {
    let mut settings = Settings::default();
    match read(&exe_dir.join(DEFAULTS_FILE)) {
        Ok(cfg) => settings.add_mapping(cfg.aircraft_mapping),
        Err(e) => settings.problems.push(e),
    }

    let user_path = user_file_path(exe_dir);
    if !user_path.exists() {
        match create_user_file(&user_path) {
            Ok(()) => settings
                .info
                .push(format!("created {}", user_path.display())),
            Err(e) => settings
                .problems
                .push(format!("could not create {}: {e}", user_path.display())),
        }
        return settings;
    }
    match read(&user_path) {
        Ok(cfg) => {
            settings.moza_port = cfg.ports.moza;
            settings.game_port = cfg.ports.game;
            settings.info.push(format!(
                "your settings: {} ({} aircraft lines)",
                user_path.display(),
                cfg.aircraft_mapping.len()
            ));
            settings.add_mapping(cfg.aircraft_mapping);
        }
        Err(e) => settings.problems.push(e),
    }
    settings
}

impl Settings {
    fn add_mapping(&mut self, mapping: HashMap<String, String>) {
        self.aircraft_mapping
            .extend(mapping.into_iter().map(|(k, v)| (k.to_lowercase(), v)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A fake install: <temp>/<name>/BepInEx/plugins/zorduzd-eran/DCS World/bin
    fn install(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("zorduzd-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let bin = root.join("BepInEx/plugins/zorduzd-eran/DCS World/bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(
            bin.join(DEFAULTS_FILE),
            "[aircraft_mapping]\n\"Fighter1\" = \"A\"\n\"COIN\" = \"B\"\n",
        )
        .unwrap();
        bin
    }

    #[test]
    fn user_file_is_outside_the_mod_folder() {
        let bin = Path::new("/g/BepInEx/plugins/zorduzd-eran/DCS World/bin");
        assert_eq!(
            user_file_path(bin),
            Path::new("/g/BepInEx/config/zorduzd-eran.cfg")
        );
        assert_eq!(
            user_file_path(Path::new("/x/bin")),
            Path::new("/x/bin/zorduzd-eran.cfg")
        );
    }

    #[test]
    fn first_start_creates_a_valid_user_file_and_never_rewrites_it() {
        let bin = install("first");
        let first = load(&bin);
        assert!(first.problems.is_empty(), "{:?}", first.problems);
        assert_eq!(first.aircraft_mapping["fighter1"], "A");
        let path = user_file_path(&bin);
        let created = fs::read_to_string(&path).unwrap();
        let second = load(&bin);
        assert!(second.problems.is_empty(), "{:?}", second.problems);
        assert_eq!(
            (second.moza_port, second.game_port),
            (Some(3476), Some(3480))
        );
        assert_eq!(second.aircraft_mapping.len(), 2);
        assert_eq!(fs::read_to_string(&path).unwrap(), created);
    }

    #[test]
    fn user_entries_win_and_survive_new_defaults() {
        let bin = install("wins");
        let path = user_file_path(&bin);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            "\u{feff}[ports]\r\ngame = 4000\r\n[aircraft_mapping]\r\n\"FIGHTER1\" = \"mine\"\r\n",
        )
        .unwrap();
        // An update replaces the shipped list.
        fs::write(
            bin.join(DEFAULTS_FILE),
            "[aircraft_mapping]\n\"fighter1\" = \"new\"\n\"trainer\" = \"C\"\n",
        )
        .unwrap();
        let s = load(&bin);
        assert!(s.problems.is_empty(), "{:?}", s.problems);
        assert_eq!((s.moza_port, s.game_port), (None, Some(4000)));
        assert_eq!(s.aircraft_mapping["fighter1"], "mine");
        assert_eq!(s.aircraft_mapping["trainer"], "C");
    }

    #[test]
    fn a_broken_user_file_is_reported_and_the_defaults_still_work() {
        let bin = install("broken");
        let path = user_file_path(&bin);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "[aircraft_mapping]\n\"a\" = \"1\"\n\"a\" = \"2\"\n").unwrap();
        let s = load(&bin);
        assert_eq!(s.problems.len(), 1);
        assert_eq!(s.aircraft_mapping["fighter1"], "A");
    }
}
