use std::{
    env,
    fs,
    path::{Path, PathBuf},
};

use thiserror::Error;

use crate::config::{JsonConfigStore, PluginConfig};

pub const DEFAULT_MOD_NAME: &str = "SSBU Adaptive AI";
pub const DEFAULT_DATA_DIR_NAME: &str = "ssbu-adaptive-ai";

#[derive(Clone, Debug, PartialEq)]
pub struct YuzuInstallPaths {
    pub appdata_root: PathBuf,
    pub yuzu_root: PathBuf,
    pub sdmc_root: PathBuf,
    pub ultimate_root: PathBuf,
    pub mods_root: PathBuf,
}

impl YuzuInstallPaths {
    pub fn detect() -> Result<Self, DeployError> {
        let appdata = env::var_os("APPDATA")
            .map(PathBuf::from)
            .ok_or(DeployError::MissingAppData)?;
        Ok(Self::from_appdata_root(appdata))
    }

    pub fn from_appdata_root(appdata_root: impl Into<PathBuf>) -> Self {
        let appdata_root = appdata_root.into();
        let yuzu_root = appdata_root.join("yuzu");
        let sdmc_root = yuzu_root.join("sdmc");
        let ultimate_root = sdmc_root.join("ultimate");
        let mods_root = ultimate_root.join("mods");

        Self {
            appdata_root,
            yuzu_root,
            sdmc_root,
            ultimate_root,
            mods_root,
        }
    }

    pub fn deployment_target(
        &self,
        mod_name: impl Into<String>,
        data_dir_name: impl Into<String>,
    ) -> DeploymentTarget {
        let mod_name = mod_name.into();
        let data_dir_name = data_dir_name.into();
        let mod_root = self.mods_root.join(&mod_name);
        let data_root = self.ultimate_root.join(&data_dir_name);

        DeploymentTarget {
            mod_name,
            data_dir_name,
            mod_root: mod_root.clone(),
            plugin_path: mod_root.join("plugin.nro"),
            data_root: data_root.clone(),
            config_path: data_root.join("config").join("plugin.json"),
            captures_root: data_root.join("captures"),
            observations_root: data_root.join("observations"),
            personas_root: data_root.join("personas"),
            state_signals_root: data_root.join("state-signals"),
            profiles_root: data_root.join("profiles"),
        }
    }
}

fn target_sd_data_root(data_dir_name: &str) -> PathBuf {
    PathBuf::from(format!("sd:/ultimate/{data_dir_name}"))
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeploymentTarget {
    pub mod_name: String,
    pub data_dir_name: String,
    pub mod_root: PathBuf,
    pub plugin_path: PathBuf,
    pub data_root: PathBuf,
    pub config_path: PathBuf,
    pub captures_root: PathBuf,
    pub observations_root: PathBuf,
    pub personas_root: PathBuf,
    pub state_signals_root: PathBuf,
    pub profiles_root: PathBuf,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeploymentSummary {
    pub plugin_path: Option<PathBuf>,
    pub config_path: PathBuf,
    pub data_root: PathBuf,
    pub captures_root: PathBuf,
    pub observations_root: PathBuf,
    pub personas_root: PathBuf,
    pub state_signals_root: PathBuf,
    pub profiles_root: PathBuf,
}

#[derive(Debug, Error)]
pub enum DeployError {
    #[error("APPDATA is not set")]
    MissingAppData,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("config error: {0}")]
    Config(#[from] crate::config::ConfigError),
    #[error("plugin artifact does not exist: {0}")]
    MissingPluginArtifact(PathBuf),
}

pub fn initialize_yuzu_layout(
    target: &DeploymentTarget,
    config: &PluginConfig,
) -> Result<DeploymentSummary, DeployError> {
    fs::create_dir_all(&target.mod_root)?;
    fs::create_dir_all(&target.captures_root)?;
    fs::create_dir_all(&target.observations_root)?;
    fs::create_dir_all(&target.personas_root)?;
    fs::create_dir_all(&target.state_signals_root)?;
    fs::create_dir_all(&target.profiles_root)?;

    let mut config = config.clone();
    config.data_root = target_sd_data_root(&target.data_dir_name);
    let store = JsonConfigStore::new(&target.config_path);
    store.save(&config)?;

    Ok(DeploymentSummary {
        plugin_path: None,
        config_path: target.config_path.clone(),
        data_root: target.data_root.clone(),
        captures_root: target.captures_root.clone(),
        observations_root: target.observations_root.clone(),
        personas_root: target.personas_root.clone(),
        state_signals_root: target.state_signals_root.clone(),
        profiles_root: target.profiles_root.clone(),
    })
}

pub fn deploy_to_yuzu(
    plugin_artifact: impl AsRef<Path>,
    target: &DeploymentTarget,
    config: &PluginConfig,
) -> Result<DeploymentSummary, DeployError> {
    let plugin_artifact = plugin_artifact.as_ref();
    if !plugin_artifact.exists() {
        return Err(DeployError::MissingPluginArtifact(
            plugin_artifact.to_path_buf(),
        ));
    }

    let _layout = initialize_yuzu_layout(target, config)?;

    let backup_path = target.plugin_path.with_extension("nro.bak");
    if backup_path.exists() {
        fs::remove_file(&backup_path)?;
    }
    if target.plugin_path.exists() {
        fs::copy(&target.plugin_path, &backup_path)?;
    }

    fs::copy(plugin_artifact, &target.plugin_path)?;

    Ok(DeploymentSummary {
        plugin_path: Some(target.plugin_path.clone()),
        config_path: target.config_path.clone(),
        data_root: target.data_root.clone(),
        captures_root: target.captures_root.clone(),
        observations_root: target.observations_root.clone(),
        personas_root: target.personas_root.clone(),
        state_signals_root: target.state_signals_root.clone(),
        profiles_root: target.profiles_root.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yuzu_paths_resolve_expected_layout() {
        let paths = YuzuInstallPaths::from_appdata_root(r"C:\Users\tester\AppData\Roaming");
        let target = paths.deployment_target("SSBU Adaptive AI", "ssbu-adaptive-ai");

        assert_eq!(
            target.plugin_path,
            PathBuf::from(
                r"C:\Users\tester\AppData\Roaming\yuzu\sdmc\ultimate\mods\SSBU Adaptive AI\plugin.nro"
            )
        );
        assert_eq!(
            target.config_path,
            PathBuf::from(
                r"C:\Users\tester\AppData\Roaming\yuzu\sdmc\ultimate\ssbu-adaptive-ai\config\plugin.json"
            )
        );
    }

    #[test]
    fn initialize_layout_writes_config_to_data_root() {
        let temp = tempfile::tempdir().expect("temp dir");
        let paths = YuzuInstallPaths::from_appdata_root(temp.path());
        let target = paths.deployment_target(DEFAULT_MOD_NAME, DEFAULT_DATA_DIR_NAME);
        let config = PluginConfig::default();

        let summary = initialize_yuzu_layout(&target, &config).expect("init layout");

        assert!(summary.config_path.exists());
        assert!(summary.captures_root.exists());
        assert!(summary.observations_root.exists());
        assert!(summary.personas_root.exists());
        assert!(summary.state_signals_root.exists());
        assert!(summary.profiles_root.exists());

        let stored = JsonConfigStore::new(&summary.config_path)
            .load_or_default()
            .expect("load config");
        assert_eq!(
            stored.data_root,
            PathBuf::from("sd:/ultimate/ssbu-adaptive-ai")
        );
    }

    #[test]
    fn deploy_to_yuzu_copies_plugin_and_keeps_backup() {
        let temp = tempfile::tempdir().expect("temp dir");
        let paths = YuzuInstallPaths::from_appdata_root(temp.path());
        let target = paths.deployment_target(DEFAULT_MOD_NAME, DEFAULT_DATA_DIR_NAME);
        let artifact = temp.path().join("plugin.nro");
        fs::write(&artifact, b"plugin-v1").expect("write plugin");

        deploy_to_yuzu(&artifact, &target, &PluginConfig::default()).expect("first deploy");
        fs::write(&artifact, b"plugin-v2").expect("overwrite plugin artifact");
        deploy_to_yuzu(&artifact, &target, &PluginConfig::default()).expect("second deploy");

        assert_eq!(
            fs::read(&target.plugin_path).expect("deployed plugin"),
            b"plugin-v2"
        );
        assert_eq!(
            fs::read(target.plugin_path.with_extension("nro.bak")).expect("backup"),
            b"plugin-v1"
        );
    }
}
