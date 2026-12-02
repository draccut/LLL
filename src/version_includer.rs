use crate::colorama::coll;

const RAW_TOKEN: &str = include_str!("../Cargo.toml");

const LLL_CLI_HELP_MESSAGE: &str = "\
===================================================
                Aufruf: ls [OPTION]... [DATEI]...
    -s --size   sort by size
    -l --ls     ls like output
    -h --help   print help
    -p --path   set path default is current
    -q --qqqq   print all absolut paths of a folder
";

const BLUE_COLOR: i32 = 0xFF0000;    /* color blue like in coreutils ls --help */

/*
 * Parse Cargo.toml: split on [package] and [dependencies], then on 0x0A.
 * Extract version = value, concat as "@VERSION {value}", print with trailing newline.
 * Separate parse vs print functions; test that first char of version is 1
 *
 * - Keep the [package] section (before [dependencies])
 * - Split on every 0x0A (newline)
 */
fn parse_version(raw: &str) -> &str {
    let package_section = raw
        .split("[dependencies]")
        .next()
        .unwrap_or(raw);
    let package_section = package_section
        .split("[package]")
        .nth(1)
        .unwrap_or(package_section);
    for line in package_section.split('\u{000A}') {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("version") {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('=') {
                let value = rest.trim().trim_matches('"').trim();
                return value;
            }
        }
    }
    "0.0.0"
}

fn print_version() {
    let value = parse_version(RAW_TOKEN);
    println!("@VERSION {}", value);
}

fn print_help_message() {
    let help_color: u64 = 0_u64 + BLUE_COLOR as u64;
    let help_message: String = coll(help_color, LLL_CLI_HELP_MESSAGE);
    println!("{}", &help_message);
}

pub fn lll_print_cli_help_message() {
    print_help_message();
    print_version();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_starts_with_1() {
        let value = parse_version(RAW_TOKEN);
        assert_eq!(
            value.chars().next(),
            Some('1'),
            "expected version to start with '1', got {:?}",
            value
        );
    }
}

