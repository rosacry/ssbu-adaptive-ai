use std::process::Command;

use serde::{Deserialize, Serialize};
use skyline_plugin::{
    config::{JsonConfigStore, PluginConfig, RuntimeCandidateSourceMode},
    deploy::{DEFAULT_DATA_DIR_NAME, DEFAULT_MOD_NAME, YuzuInstallPaths},
};
use thiserror::Error;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EmulatorFamily {
    Yuzu,
    Suyu,
    Ryujinx,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct EmulatorProcessInfo {
    pub family: EmulatorFamily,
    pub process_name: String,
    pub pid: u32,
    pub path: Option<String>,
    pub main_window_title: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct EmulatorModuleInfo {
    pub module_name: String,
    pub file_name: String,
    pub base_address: Option<String>,
    pub module_memory_size: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct YuzuSessionSummary {
    pub processes: Vec<EmulatorProcessInfo>,
    pub selected_process: Option<EmulatorProcessInfo>,
    pub ultimate_window_detected: bool,
    pub mods_root: Option<String>,
    pub target_mod_root: Option<String>,
    pub target_plugin_path: Option<String>,
    pub target_data_root: Option<String>,
    pub target_config_path: Option<String>,
    pub target_observations_root: Option<String>,
    pub target_state_signals_root: Option<String>,
    pub plugin_deployed: bool,
    pub config_exists: bool,
    pub observation_tracing_enabled: bool,
    pub active_state_signal_manifest: Option<String>,
    pub active_state_signal_manifest_path: Option<String>,
    pub runtime_candidate_source_mode: Option<RuntimeCandidateSourceMode>,
    pub effective_runtime_candidate_source_mode: Option<RuntimeCandidateSourceMode>,
    pub module_count: usize,
    pub modules: Vec<EmulatorModuleInfo>,
    pub plugin_config: Option<PluginConfig>,
}

#[derive(Debug, Error)]
pub enum HostProbeError {
    #[error("host emulator probing is only supported on Windows")]
    UnsupportedPlatform,
    #[error("failed to launch PowerShell: {0}")]
    Io(#[from] std::io::Error),
    #[error("PowerShell probe failed: {0}")]
    CommandFailed(String),
    #[error("failed to parse probe output: {0}")]
    Parse(#[from] serde_json::Error),
}

#[derive(Deserialize)]
struct RawProcessProbe {
    process_name: String,
    pid: u32,
    path: Option<String>,
    main_window_title: Option<String>,
}

#[derive(Deserialize)]
struct RawModuleProbe {
    module_name: String,
    file_name: String,
    base_address: Option<String>,
    module_memory_size: Option<u64>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum JsonOneOrMany<T> {
    One(T),
    Many(Vec<T>),
}

pub fn discover_emulator_processes() -> Result<Vec<EmulatorProcessInfo>, HostProbeError> {
    if !cfg!(windows) {
        return Err(HostProbeError::UnsupportedPlatform);
    }

    let script = r#"
$ErrorActionPreference = 'Stop'
[array]$processes = Get-Process |
    Where-Object {
        $_.ProcessName -like '*yuzu*' -or
        $_.ProcessName -like '*suyu*' -or
        $_.ProcessName -like '*ryujinx*'
    } |
    ForEach-Object {
        [pscustomobject]@{
            process_name = $_.ProcessName
            pid = $_.Id
            path = $(try { $_.Path } catch { $null })
            main_window_title = $(try { $_.MainWindowTitle } catch { $null })
        }
    }

ConvertTo-Json -InputObject @($processes) -Depth 4 -Compress
"#;

    let stdout = run_powershell_json(script)?;
    if stdout.is_empty() {
        return Ok(Vec::new());
    }

    let raw: Vec<RawProcessProbe> = parse_json_list(&stdout)?;
    let mut processes = raw
        .into_iter()
        .filter_map(|process| {
            let family = family_from_process_name(&process.process_name)?;
            Some(EmulatorProcessInfo {
                family,
                process_name: process.process_name,
                pid: process.pid,
                path: process.path,
                main_window_title: process.main_window_title.and_then(normalize_title),
            })
        })
        .collect::<Vec<_>>();
    processes.sort_by_key(process_sort_key);
    Ok(processes)
}

pub fn inspect_process_modules(pid: u32) -> Result<Vec<EmulatorModuleInfo>, HostProbeError> {
    if !cfg!(windows) {
        return Err(HostProbeError::UnsupportedPlatform);
    }

    let script = format!(
        r#"
$ErrorActionPreference = 'Stop'
[array]$modules = Get-Process -Id {pid} -Module |
    ForEach-Object {{
        [pscustomobject]@{{
            module_name = $_.ModuleName
            file_name = $_.FileName
            base_address = $(if ($_.BaseAddress) {{ '0x{{0:X}}' -f [UInt64]$_.BaseAddress.ToInt64() }} else {{ $null }})
            module_memory_size = $(try {{ [UInt64]$_.ModuleMemorySize }} catch {{ $null }})
        }}
    }}

ConvertTo-Json -InputObject @($modules) -Depth 4 -Compress
"#
    );

    let stdout = run_powershell_json(&script)?;
    if stdout.is_empty() {
        return Ok(Vec::new());
    }

    let raw: Vec<RawModuleProbe> = parse_json_list(&stdout)?;
    let mut modules = raw
        .into_iter()
        .map(|module| EmulatorModuleInfo {
            module_name: module.module_name,
            file_name: module.file_name,
            base_address: module.base_address,
            module_memory_size: module.module_memory_size,
        })
        .collect::<Vec<_>>();
    modules.sort_by(|left, right| left.module_name.cmp(&right.module_name));
    Ok(modules)
}

pub fn inspect_yuzu_session(mod_name: Option<&str>) -> Result<YuzuSessionSummary, HostProbeError> {
    let processes = discover_emulator_processes()?
        .into_iter()
        .filter(|process| process.family == EmulatorFamily::Yuzu)
        .collect::<Vec<_>>();
    let selected_process = processes.first().cloned();
    let modules = if let Some(process) = selected_process.as_ref() {
        inspect_process_modules(process.pid)?
    } else {
        Vec::new()
    };
    let ultimate_window_detected = selected_process
        .as_ref()
        .and_then(|process| process.main_window_title.as_deref())
        .map(looks_like_smash_ultimate_title)
        .unwrap_or(false);

    let Ok(paths) = YuzuInstallPaths::detect() else {
        return Ok(YuzuSessionSummary {
            processes,
            selected_process,
            ultimate_window_detected,
            mods_root: None,
            target_mod_root: None,
            target_plugin_path: None,
            target_data_root: None,
            target_config_path: None,
            target_observations_root: None,
            target_state_signals_root: None,
            plugin_deployed: false,
            config_exists: false,
            observation_tracing_enabled: false,
            active_state_signal_manifest: None,
            active_state_signal_manifest_path: None,
            runtime_candidate_source_mode: None,
            effective_runtime_candidate_source_mode: None,
            module_count: modules.len(),
            modules,
            plugin_config: None,
        });
    };

    let target = paths.deployment_target(
        mod_name.unwrap_or(DEFAULT_MOD_NAME).to_string(),
        DEFAULT_DATA_DIR_NAME,
    );
    let config_store = JsonConfigStore::new(&target.config_path);
    let config = if target.config_path.exists() {
        Some(
            config_store
                .load_or_default()
                .map_err(|error| HostProbeError::CommandFailed(error.to_string()))?,
        )
    } else {
        None
    };
    let observation_tracing_enabled = config
        .as_ref()
        .map(|config| config.write_observation_traces)
        .unwrap_or(false);
    let active_state_signal_manifest = config
        .as_ref()
        .and_then(|config| config.active_state_signal_manifest.clone());
    let active_state_signal_manifest_path = config
        .as_ref()
        .and_then(|config| config.resolve_active_state_signal_manifest_path())
        .map(|path| path.display().to_string());
    let runtime_candidate_source_mode =
        config.as_ref().map(|config| config.runtime_candidate_source_mode);
    let effective_runtime_candidate_source_mode = config
        .as_ref()
        .map(|config| config.effective_runtime_candidate_source_mode());

    Ok(YuzuSessionSummary {
        processes,
        selected_process,
        ultimate_window_detected,
        mods_root: Some(paths.mods_root.display().to_string()),
        target_mod_root: Some(target.mod_root.display().to_string()),
        target_plugin_path: Some(target.plugin_path.display().to_string()),
        target_data_root: Some(target.data_root.display().to_string()),
        target_config_path: Some(target.config_path.display().to_string()),
        target_observations_root: Some(target.observations_root.display().to_string()),
        target_state_signals_root: Some(target.state_signals_root.display().to_string()),
        plugin_deployed: target.plugin_path.exists(),
        config_exists: target.config_path.exists(),
        observation_tracing_enabled,
        active_state_signal_manifest,
        active_state_signal_manifest_path,
        runtime_candidate_source_mode,
        effective_runtime_candidate_source_mode,
        module_count: modules.len(),
        modules,
        plugin_config: config,
    })
}

fn family_from_process_name(name: &str) -> Option<EmulatorFamily> {
    let lowered = name.to_ascii_lowercase();
    if lowered.contains("yuzu") {
        Some(EmulatorFamily::Yuzu)
    } else if lowered.contains("suyu") {
        Some(EmulatorFamily::Suyu)
    } else if lowered.contains("ryujinx") {
        Some(EmulatorFamily::Ryujinx)
    } else {
        None
    }
}

fn normalize_title(title: String) -> Option<String> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn looks_like_smash_ultimate_title(title: &str) -> bool {
    let lowered = title.to_ascii_lowercase();
    lowered.contains("smash")
        || lowered.contains("ultimate")
        || lowered.contains("01006a800016e000")
}

fn process_sort_key(process: &EmulatorProcessInfo) -> (u8, u8, u32) {
    let family_order = match process.family {
        EmulatorFamily::Yuzu => 0,
        EmulatorFamily::Suyu => 1,
        EmulatorFamily::Ryujinx => 2,
    };
    let active_window = u8::from(process.main_window_title.is_none());
    (family_order, active_window, process.pid)
}

fn parse_json_list<T>(stdout: &str) -> Result<Vec<T>, serde_json::Error>
where
    T: for<'de> Deserialize<'de>,
{
    let parsed = serde_json::from_str::<JsonOneOrMany<T>>(stdout)?;
    Ok(match parsed {
        JsonOneOrMany::One(value) => vec![value],
        JsonOneOrMany::Many(values) => values,
    })
}

fn run_powershell_json(script: &str) -> Result<String, HostProbeError> {
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()?;

    if !output.status.success() {
        return Err(HostProbeError::CommandFailed(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    struct TestProbe {
        value: u32,
    }

    #[test]
    fn process_family_detection_handles_supported_emulators() {
        assert_eq!(family_from_process_name("yuzu"), Some(EmulatorFamily::Yuzu));
        assert_eq!(family_from_process_name("suyu-mainline"), Some(EmulatorFamily::Suyu));
        assert_eq!(family_from_process_name("Ryujinx"), Some(EmulatorFamily::Ryujinx));
        assert_eq!(family_from_process_name("explorer"), None);
    }

    #[test]
    fn normalize_title_drops_empty_titles() {
        assert_eq!(normalize_title(String::new()), None);
        assert_eq!(normalize_title("   ".to_string()), None);
        assert_eq!(
            normalize_title("Super Smash Bros. Ultimate".to_string()),
            Some("Super Smash Bros. Ultimate".to_string())
        );
    }

    #[test]
    fn smash_title_detection_catches_common_yuzu_titles() {
        assert!(looks_like_smash_ultimate_title("Super Smash Bros. Ultimate"));
        assert!(looks_like_smash_ultimate_title("yuzu  |  01006A800016E000"));
        assert!(!looks_like_smash_ultimate_title("Mario Kart 8 Deluxe"));
    }

    #[test]
    fn parse_json_list_accepts_single_object() {
        let probes = parse_json_list::<TestProbe>(r#"{"value":7}"#).expect("parse");

        assert_eq!(probes, vec![TestProbe { value: 7 }]);
    }

    #[test]
    fn parse_json_list_accepts_array() {
        let probes = parse_json_list::<TestProbe>(r#"[{"value":7},{"value":9}]"#).expect("parse");

        assert_eq!(probes, vec![TestProbe { value: 7 }, TestProbe { value: 9 }]);
    }
}
