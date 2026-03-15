use std::io::{self, IsTerminal, Read};
use std::process::Command;

fn clean_url(input: &str) -> String {
    input.chars().filter(|c| !c.is_whitespace()).collect()
}

fn try_command(cmd: &str, args: &[&str]) -> Result<String, String> {
    match Command::new(cmd).args(args).output() {
        Ok(o) if o.status.success() => {
            String::from_utf8(o.stdout).map_err(|e| e.to_string())
        }
        Ok(o) => Err(String::from_utf8_lossy(&o.stderr).to_string()),
        Err(e) => Err(e.to_string()),
    }
}

fn clipboard_read() -> Result<String, String> {
    if let Ok(text) = try_command("wl-paste", &["--no-newline"]) {
        return Ok(text);
    }
    if let Ok(text) = try_command("xclip", &["-selection", "clipboard", "-o"]) {
        return Ok(text);
    }
    if let Ok(text) = try_command("xsel", &["--clipboard", "--output"]) {
        return Ok(text);
    }
    Err("No clipboard backend available".to_string())
}

fn clipboard_write(text: &str) -> Result<(), String> {
    use std::io::Write;

    let tools: &[(&str, &[&str])] = &[
        ("wl-copy", &[]),
        ("xclip", &["-selection", "clipboard"]),
        ("xsel", &["--clipboard", "--input"]),
    ];

    for (cmd, args) in tools {
        if let Ok(mut child) = Command::new(cmd)
            .args(*args)
            .stdin(std::process::Stdio::piped())
            .spawn()
        {
            if let Some(ref mut stdin) = child.stdin {
                if stdin.write_all(text.as_bytes()).is_ok() {
                    if let Ok(status) = child.wait() {
                        if status.success() {
                            return Ok(());
                        }
                    }
                }
            }
        }
    }
    Err("No clipboard backend available".to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let input = if !args.is_empty() {
        // Source 1: CLI arguments (highest priority)
        args.join(" ")
    } else if !io::stdin().is_terminal() {
        // Source 2: Stdin (piped input)
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf).unwrap_or_default();
        buf
    } else {
        // Source 3: Clipboard read (fallback)
        match clipboard_read() {
            Ok(text) => text,
            Err(e) => {
                eprintln!("Failed to read clipboard: {e}");
                std::process::exit(1);
            }
        }
    };

    let cleaned = clean_url(&input);
    println!("{cleaned}");

    // Copy to clipboard (non-fatal)
    if let Err(e) = clipboard_write(&cleaned) {
        eprintln!("Warning: could not copy to clipboard: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- clean_url tests ---

    #[test]
    fn test_clean_url_removes_spaces() {
        assert_eq!(clean_url("https://example .com/pa th"), "https://example.com/path");
    }

    #[test]
    fn test_clean_url_removes_newlines() {
        assert_eq!(
            clean_url("https://example\n.com/\npath"),
            "https://example.com/path"
        );
    }

    #[test]
    fn test_clean_url_removes_tabs() {
        assert_eq!(
            clean_url("https://example\t.com/\tpath"),
            "https://example.com/path"
        );
    }

    #[test]
    fn test_clean_url_removes_mixed_whitespace() {
        assert_eq!(
            clean_url("https://example \n.com/\t pa th"),
            "https://example.com/path"
        );
    }

    #[test]
    fn test_clean_url_preserves_valid_url() {
        assert_eq!(
            clean_url("https://example.com/path?q=1"),
            "https://example.com/path?q=1"
        );
    }

    #[test]
    fn test_clean_url_empty_input() {
        assert_eq!(clean_url(""), "");
    }

    #[test]
    fn test_clean_url_only_whitespace() {
        assert_eq!(clean_url("   \n\t  "), "");
    }

    #[test]
    fn test_clean_url_unicode_whitespace() {
        // \u{00A0} = non-breaking space, \u{2003} = em space
        assert_eq!(
            clean_url("https://example\u{00A0}.com/\u{2003}path"),
            "https://example.com/path"
        );
    }

    #[test]
    fn test_clean_url_with_query_params() {
        assert_eq!(
            clean_url("https://example.com/search ?key=value &other=123"),
            "https://example.com/search?key=value&other=123"
        );
    }

    #[test]
    fn test_clean_url_with_encoded_chars() {
        assert_eq!(
            clean_url("https://example.com/%2F path%3A value"),
            "https://example.com/%2Fpath%3Avalue"
        );
    }

    // --- clipboard tests ---

    #[test]
    fn test_clipboard_read_no_panic() {
        // Should return Ok or Err without panicking
        let _ = clipboard_read();
    }

    #[test]
    fn test_clipboard_write_no_panic() {
        // Should return Ok or Err without panicking
        let _ = clipboard_write("test");
    }

    #[test]
    fn test_try_command_success() {
        let result = try_command("echo", &["hello"]);
        assert_eq!(result, Ok("hello\n".to_string()));
    }

    #[test]
    fn test_try_command_failure() {
        let result = try_command("false", &[]);
        assert!(result.is_err());
    }
}
