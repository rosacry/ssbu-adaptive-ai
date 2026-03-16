use crate::memory::{BytePattern, ascii_byte_pattern, utf16le_byte_pattern};

#[derive(Clone, Debug)]
pub struct BuiltinSignatureDefinition {
    pub name: &'static str,
    pub description: &'static str,
    pub pattern: BytePattern,
}

pub fn yuzu_builtin_signatures() -> Vec<BuiltinSignatureDefinition> {
    vec![
        BuiltinSignatureDefinition {
            name: "ssbu_title_id_ascii",
            description: "ASCII title ID for Super Smash Bros. Ultimate",
            pattern: ascii_byte_pattern("01006A800016E000").expect("static ascii pattern"),
        },
        BuiltinSignatureDefinition {
            name: "ssbu_title_id_utf16le",
            description: "UTF-16LE title ID for Super Smash Bros. Ultimate",
            pattern: utf16le_byte_pattern("01006A800016E000").expect("static utf16 pattern"),
        },
        BuiltinSignatureDefinition {
            name: "ssbu_title_name_ascii",
            description: "ASCII game title for Super Smash Bros. Ultimate",
            pattern: ascii_byte_pattern("Super Smash Bros. Ultimate")
                .expect("static ascii pattern"),
        },
        BuiltinSignatureDefinition {
            name: "ssbu_title_name_utf16le",
            description: "UTF-16LE game title for Super Smash Bros. Ultimate",
            pattern: utf16le_byte_pattern("Super Smash Bros. Ultimate")
                .expect("static utf16 pattern"),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_signature_set_contains_expected_names() {
        let signatures = yuzu_builtin_signatures();
        let names = signatures.iter().map(|signature| signature.name).collect::<Vec<_>>();

        assert_eq!(
            names,
            vec![
                "ssbu_title_id_ascii",
                "ssbu_title_id_utf16le",
                "ssbu_title_name_ascii",
                "ssbu_title_name_utf16le",
            ]
        );
    }

    #[test]
    fn builtin_signature_patterns_are_renderable() {
        let signatures = yuzu_builtin_signatures();

        assert_eq!(signatures[0].pattern.to_display_string(), "30 31 30 30 36 41 38 30 30 30 31 36 45 30 30 30");
        assert_eq!(signatures[1].pattern.to_display_string(), "30 00 31 00 30 00 30 00 36 00 41 00 38 00 30 00 30 00 30 00 31 00 36 00 45 00 30 00 30 00 30 00");
    }
}
