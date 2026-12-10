// Modified in OxMCP.
use std::collections::BTreeMap;
use std::ffi::OsString;

#[derive(Debug, Eq, PartialEq)]
enum ToolArgs {
    Help,
    Invoke {
        pretty: bool,
        spill: bool,
        input: Vec<OsString>,
        prompt: bool,
    },
}

fn local_boolean<'a>(
    mut args: &'a [OsString],
    value: Option<&str>,
    name: &str,
    seen: bool,
) -> Result<(bool, &'a [OsString]), String> {
    if seen {
        return Err(format!("Duplicate option --{name}."));
    }
    let value = value.or_else(|| {
        let (next, rest) = args.split_first()?;
        if next != "true" && next != "false" {
            return None;
        }
        args = rest;
        next.to_str()
    });
    let parsed = match value {
        None | Some("true") => true,
        Some("false") => false,
        _ => return Err(format!("--{name} expects true or false.")),
    };
    Ok((parsed, args))
}

fn parse(
    mut args: &[OsString],
    default_stdin: &str,
    options: &BTreeMap<String, String>,
    fallback: &str,
    terminal: bool,
) -> Result<ToolArgs, String> {
    let mut fields = Vec::new();
    let mut raw = None;
    let mut pretty = None;
    let mut spill = None;
    let mut local_options = true;
    while let Some((arg, rest)) = args.split_first() {
        args = rest;
        if local_options {
            if arg == "--help" {
                return Ok(ToolArgs::Help);
            }
            if arg.as_encoded_bytes().starts_with(b"--help=") {
                return Err("--help takes no value.".into());
            }
            if arg == "--" {
                local_options = false;
                continue;
            }
        }
        if !arg.as_encoded_bytes().starts_with(b"--") {
            if !fields.is_empty() {
                return Err("Expected an option of the form --name VALUE or --name=VALUE.".into());
            }
            if raw.replace(arg.clone()).is_some() {
                return Err("Pass one JSON object, or use --name VALUE options.".into());
            }
            continue;
        }

        let option = arg
            .to_str()
            .ok_or("option must be UTF-8")?
            .strip_prefix("--")
            .unwrap();
        let (name, value) = option
            .split_once('=')
            .map_or((option, None), |(name, value)| (name, Some(value)));
        if name.is_empty() {
            return Err("Expected a name after --.".into());
        }
        if local_options && (name == "pretty" || name == "spill") {
            let seen = if name == "pretty" { pretty } else { spill };
            let (parsed, rest) = local_boolean(args, value, name, seen.is_some())?;
            args = rest;
            if name == "pretty" {
                pretty = Some(parsed);
            } else {
                spill = Some(parsed);
            }
            continue;
        }

        if raw.is_some() {
            return Err("Pass one JSON object, or use --name VALUE options.".into());
        }
        let hint = options.get(name).map_or(fallback, String::as_str);
        if hint == "json-only" {
            return Err(format!(
                "Cannot infer the type of --{name}. Pass a JSON object on stdin or as a positional argument."
            ));
        }
        let next_is_value = args
            .first()
            .is_some_and(|next| !next.as_encoded_bytes().starts_with(b"--"));
        let value = if let Some(value) = value {
            value.into()
        } else if next_is_value {
            let (next, rest) = args.split_first().unwrap();
            args = rest;
            next.clone()
        } else if hint.split('|').any(|kind| kind == "boolean") {
            "true".into()
        } else {
            return Err(format!(
                "--{name} needs a value. Use --{name}=VALUE for a value starting with --."
            ));
        };
        fields.extend([name.into(), hint.into(), value]);
    }
    let mut prompt = false;
    let input = if !fields.is_empty() {
        let mut input = vec!["--fields".into()];
        input.extend(fields);
        input
    } else if let Some(raw) = raw {
        vec![raw]
    } else {
        let input = if default_stdin == "-" {
            prompt = terminal;
            "-"
        } else if terminal {
            "{}"
        } else {
            "--stdin-or-empty"
        };
        vec![input.into()]
    };
    Ok(ToolArgs::Invoke {
        pretty: pretty.unwrap_or(false),
        spill: spill.unwrap_or(true),
        input,
        prompt,
    })
}

#[cfg(windows)]
fn native_console(handle: std::os::windows::io::RawHandle) -> bool {
    let mut mode = 0;
    // SAFETY: the standard handle need not be a console. GetConsoleMode reports
    // failure for an invalid or non-console handle and writes at most one u32.
    unsafe { windows_sys::Win32::System::Console::GetConsoleMode(handle, &mut mode) != 0 }
}

#[cfg(windows)]
pub(super) fn run(args: &[OsString]) -> anyhow::Result<std::process::ExitCode> {
    use std::io::{self, IsTerminal, Write};
    use std::os::windows::io::AsRawHandle;
    use std::process::ExitCode;

    use anyhow::{Context, bail};
    use oxmcp_ioctl::{windows::Client, write_result};
    use oxmcp_vfs::{Descriptor, search_index, tool_input};

    // On Windows current_exe gets the loaded image path from GetModuleFileNameW.
    let client = Client::open(&std::env::current_exe()?)?;
    let descriptor =
        serde_json::from_slice(&client.describe()?).context("invalid mounted tool descriptor")?;
    // Rust stdout uses WriteConsoleW for a console and byte writes for redirected output.
    let mut out = io::stdout().lock();
    let success = match descriptor {
        Descriptor::Search {
            version: 1, index, ..
        } => {
            return Ok(if search_index(&index, args, out)? {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        Descriptor::Tool {
            version: 1,
            help,
            default_stdin,
            options,
            fallback,
            ..
        } => {
            let stdin = io::stdin();
            let terminal = stdin.is_terminal();
            let parsed = match parse(args, &default_stdin, &options, &fallback, terminal) {
                Ok(parsed) => parsed,
                Err(error) => {
                    let _ = writeln!(
                        io::stderr().lock(),
                        "{error}\nRun this tool with --help for usage."
                    );
                    return Ok(ExitCode::from(2));
                }
            };
            match parsed {
                ToolArgs::Help => {
                    out.write_all(help.as_bytes())?;
                    true
                }
                ToolArgs::Invoke {
                    pretty,
                    spill,
                    input,
                    prompt,
                } => {
                    if prompt {
                        let eof = if native_console(stdin.as_raw_handle()) {
                            "Ctrl-Z then Enter"
                        } else {
                            "Ctrl-D"
                        };
                        let _ = writeln!(
                            io::stderr().lock(),
                            "Expected a JSON object on stdin. Enter it and press {eof}, or use {{}} for a call with no arguments."
                        );
                    }
                    let (bytes, status) = client.invoke(&tool_input(&input)?)?;
                    write_result(&bytes, pretty, spill, status, &mut out, io::stderr().lock())?
                }
            }
        }
        _ => bail!("unsupported mounted tool descriptor version"),
    };
    out.flush()?;
    Ok(if success {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn parse_args(args: &[&str], default_stdin: &str, terminal: bool) -> Result<ToolArgs, String> {
        let options = [
            ("name", "string"),
            ("pretty", "boolean"),
            ("spill", "boolean"),
            ("help", "string"),
            ("bool", "boolean|string"),
            ("array", "array"),
            ("int", "integer"),
            ("recursive", "json-only"),
            ("forbidden", "forbidden"),
        ]
        .into_iter()
        .map(|(key, ty)| (key.into(), ty.into()))
        .collect();
        parse(
            &args.iter().copied().map(OsString::from).collect::<Vec<_>>(),
            default_stdin,
            &options,
            "auto",
            terminal,
        )
    }

    fn input(args: &[&str]) -> (bool, bool, Value) {
        let ToolArgs::Invoke {
            pretty,
            spill,
            input,
            ..
        } = parse_args(args, "{}", true).unwrap()
        else {
            panic!("expected invocation")
        };
        (
            pretty,
            spill,
            serde_json::from_slice(&oxmcp_vfs::tool_input(&input).unwrap()).unwrap(),
        )
    }

    #[test]
    fn matches_shell_tool_options_and_values() {
        assert_eq!(
            parse_args(&["--help", "--name"], "{}", false),
            Ok(ToolArgs::Help)
        );
        assert_eq!(
            input(&[
                "--pretty",
                "false",
                "--spill=false",
                "--name=--option",
                "--array",
                "[]",
                "--bool"
            ]),
            (
                false,
                false,
                json!({"name":"--option", "array":[], "bool":true})
            )
        );
        assert_eq!(
            input(&["--name=", "--int=7", "--bool=false"]),
            (false, true, json!({"name":"", "int":7, "bool":false}))
        );
    }

    #[test]
    fn supports_delimiter_positional_and_console_defaults() {
        assert_eq!(
            input(&[
                "--pretty",
                "true",
                "--spill=false",
                "--",
                "--pretty",
                "--spill",
                "--help=value",
                "--int",
                "-2"
            ]),
            (
                true,
                false,
                json!({"pretty":true, "spill":true, "help":"value", "int":-2})
            )
        );
        assert_eq!(
            input(&["--pretty", "{\"key\":1}"]),
            (true, true, json!({"key":1}))
        );
        for (default, terminal, expected, prompt) in [
            ("{}", true, "{}", false),
            ("{}", false, "--stdin-or-empty", false),
            ("-", true, "-", true),
            ("-", false, "-", false),
        ] {
            assert_eq!(
                parse_args(&[], default, terminal),
                Ok(ToolArgs::Invoke {
                    pretty: false,
                    spill: true,
                    input: vec![expected.into()],
                    prompt
                })
            );
        }
        assert_eq!(
            parse_args(&["-"], "-", true),
            Ok(ToolArgs::Invoke {
                pretty: false,
                spill: true,
                input: vec!["-".into()],
                prompt: false
            })
        );
    }

    #[test]
    fn separates_usage_errors_from_helper_validation() {
        for args in [
            &["--help=1"][..],
            &["--pretty=false", "--pretty"],
            &["--pretty=yes"],
            &["--spill=false", "--spill"],
            &["--spill=yes"],
            &["--name", "--int", "1"],
            &["--name=ok", "{}"],
            &["{}", "--name=ok"],
            &["{}", "{}"],
            &["--", "--"],
            &["--=x"],
            &["--recursive=1"],
        ] {
            assert!(parse_args(args, "{}", true).is_err(), "{args:?}");
        }
        for args in [
            ["--int", "one"],
            ["--forbidden", "1"],
            ["--int=1", "--int=2"],
        ] {
            let ToolArgs::Invoke { input, .. } = parse_args(&args, "{}", true).unwrap() else {
                panic!()
            };
            assert!(oxmcp_vfs::tool_input(&input).is_err(), "{args:?}");
        }
    }
}
