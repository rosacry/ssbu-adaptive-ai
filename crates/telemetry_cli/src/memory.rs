use serde::Serialize;
use thiserror::Error;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryRegionState {
    Commit,
    Reserve,
    Free,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProcessMemoryRegion {
    pub base_address: u64,
    pub end_address: u64,
    pub region_size: u64,
    pub state: MemoryRegionState,
    pub protection: Option<String>,
    pub kind: Option<String>,
    pub readable: bool,
    pub writable: bool,
    pub executable: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BytePattern {
    bytes: Vec<Option<u8>>,
}

#[cfg_attr(windows, allow(dead_code))]
#[derive(Debug, Error)]
pub enum ProcessMemoryError {
    #[error("host process memory probing is only supported on Windows")]
    UnsupportedPlatform,
    #[error("address {0:#x} is out of range for this host")]
    AddressOutOfRange(u64),
    #[error("failed to open process {pid}: {source}")]
    OpenProcess { pid: u32, source: std::io::Error },
    #[error("failed to read process {pid} memory at {address:#x}: {source}")]
    Read {
        pid: u32,
        address: u64,
        source: std::io::Error,
    },
}

#[derive(Debug, Error, PartialEq)]
pub enum BytePatternError {
    #[error("byte pattern cannot be empty")]
    Empty,
    #[error("invalid byte token '{token}'")]
    InvalidToken { token: String },
    #[error("invalid hex byte '{token}': {source}")]
    InvalidHex {
        token: String,
        #[source]
        source: std::num::ParseIntError,
    },
    #[error("byte pattern must contain full bytes")]
    OddLength,
}

pub fn list_process_memory_regions(pid: u32) -> Result<Vec<ProcessMemoryRegion>, ProcessMemoryError> {
    platform::list_process_memory_regions(pid)
}

pub fn read_process_memory_bytes(
    pid: u32,
    address: u64,
    length: usize,
) -> Result<Vec<u8>, ProcessMemoryError> {
    platform::read_process_memory_bytes(pid, address, length)
}

pub fn parse_byte_pattern(value: &str) -> Result<BytePattern, BytePatternError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(BytePatternError::Empty);
    }

    let bytes = if trimmed.chars().any(char::is_whitespace) {
        trimmed
            .split_whitespace()
            .map(parse_byte_token)
            .collect::<Result<Vec<_>, _>>()?
    } else {
        parse_compact_pattern(trimmed)?
    };

    if bytes.is_empty() {
        return Err(BytePatternError::Empty);
    }

    Ok(BytePattern { bytes })
}

pub fn literal_byte_pattern(bytes: &[u8]) -> Result<BytePattern, BytePatternError> {
    if bytes.is_empty() {
        return Err(BytePatternError::Empty);
    }

    Ok(BytePattern {
        bytes: bytes.iter().copied().map(Some).collect(),
    })
}

pub fn ascii_byte_pattern(value: &str) -> Result<BytePattern, BytePatternError> {
    if value.is_empty() {
        return Err(BytePatternError::Empty);
    }

    literal_byte_pattern(value.as_bytes())
}

pub fn utf16le_byte_pattern(value: &str) -> Result<BytePattern, BytePatternError> {
    if value.is_empty() {
        return Err(BytePatternError::Empty);
    }

    let bytes = value
        .encode_utf16()
        .flat_map(|code_unit| code_unit.to_le_bytes())
        .collect::<Vec<_>>();
    literal_byte_pattern(&bytes)
}

pub fn scan_bytes(bytes: &[u8], pattern: &BytePattern, max_matches: usize) -> Vec<usize> {
    let pattern_len = pattern.len();
    if pattern_len == 0 || bytes.len() < pattern_len || max_matches == 0 {
        return Vec::new();
    }

    let mut matches = Vec::new();
    for start in 0..=bytes.len() - pattern_len {
        if pattern
            .bytes
            .iter()
            .zip(&bytes[start..start + pattern_len])
            .all(|(expected, actual)| expected.is_none_or(|expected| expected == *actual))
        {
            matches.push(start);
            if matches.len() >= max_matches {
                break;
            }
        }
    }

    matches
}

impl BytePattern {
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn to_display_string(&self) -> String {
        self.bytes
            .iter()
            .map(|byte| match byte {
                Some(byte) => format!("{byte:02X}"),
                None => "??".to_string(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn parse_compact_pattern(value: &str) -> Result<Vec<Option<u8>>, BytePatternError> {
    let sanitized = value.replace(['_', '-'], "");
    if sanitized.is_empty() {
        return Err(BytePatternError::Empty);
    }
    if sanitized.len() % 2 != 0 {
        return Err(BytePatternError::OddLength);
    }

    sanitized
        .as_bytes()
        .chunks(2)
        .map(|chunk| {
            let token = std::str::from_utf8(chunk).expect("hex chunks are valid utf8");
            parse_byte_token(token)
        })
        .collect()
}

fn parse_byte_token(token: &str) -> Result<Option<u8>, BytePatternError> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return Err(BytePatternError::InvalidToken {
            token: token.to_string(),
        });
    }

    if matches!(trimmed, "?" | "??") {
        return Ok(None);
    }

    if trimmed.len() != 2 || !trimmed.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err(BytePatternError::InvalidToken {
            token: trimmed.to_string(),
        });
    }

    u8::from_str_radix(trimmed, 16).map(Some).map_err(|source| BytePatternError::InvalidHex {
        token: trimmed.to_string(),
        source,
    })
}

#[cfg(windows)]
mod platform {
    use std::{
        io,
        mem::{size_of, zeroed},
        ptr,
    };

    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE},
        System::{
            Diagnostics::Debug::ReadProcessMemory,
            Memory::{
                MEM_COMMIT, MEM_FREE, MEM_IMAGE, MEM_MAPPED, MEM_PRIVATE, MEM_RESERVE,
                MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ,
                PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS,
                PAGE_NOCACHE, PAGE_READONLY, PAGE_READWRITE, PAGE_TARGETS_INVALID,
                PAGE_WRITECOMBINE, PAGE_WRITECOPY, VirtualQueryEx,
            },
            Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ},
        },
    };

    use super::{MemoryRegionState, ProcessMemoryError, ProcessMemoryRegion};

    pub fn list_process_memory_regions(
        pid: u32,
    ) -> Result<Vec<ProcessMemoryRegion>, ProcessMemoryError> {
        let process = ProcessHandle::open(pid)?;
        let mut address = 0usize;
        let mut regions = Vec::new();

        loop {
            let mut info = unsafe { zeroed::<MEMORY_BASIC_INFORMATION>() };
            let queried = unsafe {
                VirtualQueryEx(
                    process.raw(),
                    address as *const _,
                    &mut info,
                    size_of::<MEMORY_BASIC_INFORMATION>(),
                )
            };
            if queried == 0 {
                break;
            }

            let base_address = info.BaseAddress as usize as u64;
            let region_size = info.RegionSize as u64;
            if region_size == 0 {
                break;
            }

            let end_address = base_address.saturating_add(region_size);
            let state = decode_state(info.State);
            let protection = decode_protection(info.Protect);
            let (readable, writable, executable) = decode_access(info.State, info.Protect);
            let kind = decode_kind(info.Type);

            regions.push(ProcessMemoryRegion {
                base_address,
                end_address,
                region_size,
                state,
                protection,
                kind,
                readable,
                writable,
                executable,
            });

            let next_address = base_address.saturating_add(region_size) as usize;
            if next_address <= address {
                break;
            }
            address = next_address;
        }

        Ok(regions)
    }

    pub fn read_process_memory_bytes(
        pid: u32,
        address: u64,
        length: usize,
    ) -> Result<Vec<u8>, ProcessMemoryError> {
        let process = ProcessHandle::open(pid)?;
        let address = usize::try_from(address)
            .map_err(|_| ProcessMemoryError::AddressOutOfRange(address))?;
        let mut buffer = vec![0u8; length];
        let mut bytes_read = 0usize;
        let result = unsafe {
            ReadProcessMemory(
                process.raw(),
                address as *const _,
                buffer.as_mut_ptr() as *mut _,
                length,
                &mut bytes_read,
            )
        };
        if result == 0 {
            return Err(ProcessMemoryError::Read {
                pid,
                address: address as u64,
                source: io::Error::last_os_error(),
            });
        }

        buffer.truncate(bytes_read);
        Ok(buffer)
    }

    struct ProcessHandle(HANDLE);

    impl ProcessHandle {
        fn open(pid: u32) -> Result<Self, ProcessMemoryError> {
            let handle = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid) };
            if handle == ptr::null_mut() {
                return Err(ProcessMemoryError::OpenProcess {
                    pid,
                    source: io::Error::last_os_error(),
                });
            }

            Ok(Self(handle))
        }

        fn raw(&self) -> HANDLE {
            self.0
        }
    }

    impl Drop for ProcessHandle {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    fn decode_state(state: u32) -> MemoryRegionState {
        match state {
            MEM_COMMIT => MemoryRegionState::Commit,
            MEM_RESERVE => MemoryRegionState::Reserve,
            MEM_FREE => MemoryRegionState::Free,
            _ => MemoryRegionState::Unknown,
        }
    }

    fn decode_kind(kind: u32) -> Option<String> {
        match kind {
            MEM_IMAGE => Some("image".to_string()),
            MEM_MAPPED => Some("mapped".to_string()),
            MEM_PRIVATE => Some("private".to_string()),
            0 => None,
            _ => Some(format!("unknown({kind:#x})")),
        }
    }

    fn decode_protection(protect: u32) -> Option<String> {
        if protect == 0 {
            return None;
        }

        let mut flags = Vec::new();
        let base = protect
            & !(PAGE_GUARD | PAGE_NOCACHE | PAGE_WRITECOMBINE | PAGE_TARGETS_INVALID);
        flags.push(match base {
            PAGE_NOACCESS => "no_access",
            PAGE_READONLY => "read_only",
            PAGE_READWRITE => "read_write",
            PAGE_WRITECOPY => "write_copy",
            PAGE_EXECUTE => "execute",
            PAGE_EXECUTE_READ => "execute_read",
            PAGE_EXECUTE_READWRITE => "execute_read_write",
            PAGE_EXECUTE_WRITECOPY => "execute_write_copy",
            _ => return Some(format!("unknown({protect:#x})")),
        });

        if protect & PAGE_GUARD != 0 {
            flags.push("guard");
        }
        if protect & PAGE_NOCACHE != 0 {
            flags.push("nocache");
        }
        if protect & PAGE_WRITECOMBINE != 0 {
            flags.push("writecombine");
        }
        if protect & PAGE_TARGETS_INVALID != 0 {
            flags.push("targets_invalid");
        }

        Some(flags.join("|"))
    }

    fn decode_access(state: u32, protect: u32) -> (bool, bool, bool) {
        if state != MEM_COMMIT || protect == 0 || protect & PAGE_GUARD != 0 {
            return (false, false, false);
        }

        let base = protect
            & !(PAGE_GUARD | PAGE_NOCACHE | PAGE_WRITECOMBINE | PAGE_TARGETS_INVALID);
        match base {
            PAGE_NOACCESS => (false, false, false),
            PAGE_READONLY => (true, false, false),
            PAGE_READWRITE => (true, true, false),
            PAGE_WRITECOPY => (true, true, false),
            PAGE_EXECUTE => (false, false, true),
            PAGE_EXECUTE_READ => (true, false, true),
            PAGE_EXECUTE_READWRITE => (true, true, true),
            PAGE_EXECUTE_WRITECOPY => (true, true, true),
            _ => (false, false, false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_pattern_parser_accepts_spaced_hex_and_wildcards() {
        let pattern = parse_byte_pattern("4D 5A ?? 00").expect("parse pattern");

        assert_eq!(pattern.to_display_string(), "4D 5A ?? 00");
    }

    #[test]
    fn byte_pattern_parser_accepts_compact_hex() {
        let pattern = parse_byte_pattern("4D5A9000").expect("parse pattern");

        assert_eq!(pattern.to_display_string(), "4D 5A 90 00");
    }

    #[test]
    fn ascii_byte_pattern_encodes_text_as_literal_bytes() {
        let pattern = ascii_byte_pattern("MZ").expect("ascii pattern");

        assert_eq!(pattern.to_display_string(), "4D 5A");
    }

    #[test]
    fn utf16le_byte_pattern_encodes_text_as_utf16le_bytes() {
        let pattern = utf16le_byte_pattern("A").expect("utf16 pattern");

        assert_eq!(pattern.to_display_string(), "41 00");
    }

    #[test]
    fn byte_pattern_parser_rejects_odd_length_compact_input() {
        let error = parse_byte_pattern("4D5").expect_err("odd length");

        assert_eq!(error, BytePatternError::OddLength);
    }

    #[test]
    fn scan_bytes_finds_wildcard_pattern_offsets() {
        let pattern = parse_byte_pattern("AA ?? CC").expect("parse pattern");
        let matches = scan_bytes(&[0x00, 0xAA, 0x10, 0xCC, 0xAA, 0x20, 0xCC], &pattern, 16);

        assert_eq!(matches, vec![1, 4]);
    }

    #[cfg(windows)]
    #[test]
    fn can_read_current_process_memory() {
        static EXPECTED: [u8; 8] = [0x13, 0x37, 0xAA, 0x55, 0x10, 0x20, 0x30, 0x40];

        let bytes = read_process_memory_bytes(
            std::process::id(),
            EXPECTED.as_ptr() as usize as u64,
            EXPECTED.len(),
        )
        .expect("read process memory");

        assert_eq!(bytes, EXPECTED);
    }

    #[cfg(windows)]
    #[test]
    fn can_list_current_process_memory_regions() {
        let probe_address = can_list_current_process_memory_regions as *const () as usize as u64;
        let regions = list_process_memory_regions(std::process::id()).expect("list regions");

        assert!(!regions.is_empty());
        assert!(regions.iter().any(|region| {
            region.base_address <= probe_address
                && region.end_address > probe_address
                && region.state == MemoryRegionState::Commit
        }));
    }
}

#[cfg(not(windows))]
mod platform {
    use super::{ProcessMemoryError, ProcessMemoryRegion};

    pub fn list_process_memory_regions(
        _pid: u32,
    ) -> Result<Vec<ProcessMemoryRegion>, ProcessMemoryError> {
        Err(ProcessMemoryError::UnsupportedPlatform)
    }

    pub fn read_process_memory_bytes(
        _pid: u32,
        _address: u64,
        _length: usize,
    ) -> Result<Vec<u8>, ProcessMemoryError> {
        Err(ProcessMemoryError::UnsupportedPlatform)
    }
}
