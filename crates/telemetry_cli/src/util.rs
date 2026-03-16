use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{cli::parse_address, host::EmulatorModuleInfo};

pub(crate) fn parse_module_base_address(module: &EmulatorModuleInfo) -> Result<u64, String> {
    let base_address = module
        .base_address
        .as_deref()
        .ok_or_else(|| format!("module has no base address: {}", module.module_name))?;
    parse_address(base_address)
        .map_err(|error| format!("invalid base address for {}: {error}", module.module_name))
}

pub(crate) fn parse_module_memory_size(module: &EmulatorModuleInfo) -> Result<usize, String> {
    let size = module
        .module_memory_size
        .ok_or_else(|| format!("module has no memory size: {}", module.module_name))?;
    usize::try_from(size)
        .map_err(|_| format!("module memory size is too large for host usize: {}", module.module_name))
}

pub(crate) fn intersect_sorted(left: &[String], right: &[String]) -> Vec<String> {
    let right_set = right.iter().map(String::as_str).collect::<std::collections::BTreeSet<_>>();
    left.iter().filter(|value| right_set.contains(value.as_str())).cloned().collect()
}

pub(crate) fn difference_sorted(left: &[String], right: &[String]) -> Vec<String> {
    let right_set = right.iter().map(String::as_str).collect::<std::collections::BTreeSet<_>>();
    left.iter().filter(|value| !right_set.contains(value.as_str())).cloned().collect()
}

pub(crate) fn union_sorted(left: &[String], right: &[String]) -> Vec<String> {
    let mut combined = left.to_vec();
    combined.extend(right.iter().cloned());
    sorted_strings(&combined)
}

pub(crate) fn sorted_strings(values: &[String]) -> Vec<String> {
    let mut values = values.to_vec();
    values.sort();
    values.dedup();
    values
}

pub(crate) fn current_unix_ms() -> Result<u64, String> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("system time is before unix epoch: {error}"))?;
    u64::try_from(duration.as_millis()).map_err(|_| "unix time overflowed u64 milliseconds".to_string())
}

pub(crate) fn prepare_json_capture_directory(
    output_directory: &Path,
    directory_label: &str,
) -> Result<(), String> {
    fs::create_dir_all(output_directory).map_err(|error| {
        format!(
            "failed to create {directory_label} directory {}: {error}",
            output_directory.display()
        )
    })?;

    for entry in fs::read_dir(output_directory).map_err(|error| {
        format!(
            "failed to read {directory_label} directory {}: {error}",
            output_directory.display()
        )
    })? {
        let entry = entry.map_err(|error| {
            format!(
                "failed to enumerate {directory_label} directory {}: {error}",
                output_directory.display()
            )
        })?;

        if !entry
            .file_type()
            .map_err(|error| {
                format!(
                    "failed to inspect {directory_label} entry {}: {error}",
                    entry.path().display()
                )
            })?
            .is_file()
        {
            continue;
        }

        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("json") {
            fs::remove_file(&path).map_err(|error| {
                format!(
                    "failed to clear stale {directory_label} snapshot {}: {error}",
                    path.display()
                )
            })?;
        }
    }

    Ok(())
}

pub(crate) fn format_address(address: u64) -> String {
    format!("0x{address:X}")
}

pub(crate) fn encode_hex(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut encoded, "{byte:02X}");
    }
    encoded
}
