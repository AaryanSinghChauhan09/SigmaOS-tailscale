//! SigmaOS Tailscale CLI — thin front-end over the `SigmaOS-tailscale` library.
//!
//! Commands: version, status, up [args...], down, state.
//! up/down delegate to the real `tailscale` binary and may need privileges.

use SigmaOS_tailscale::{Tailscale, TailscaleConfig};
use std::process::exit;

fn usage() -> ! {
    eprintln!("Usage: sigmaos-tailscale <command> [args]");
    eprintln!("Commands:");
    eprintln!("  version            Show tailscale version");
    eprintln!("  status             tailscale status");
    eprintln!("  up [args...]       tailscale up (e.g. --auth-key=..., --hostname=...)");
    eprintln!("  down               tailscale down");
    eprintln!("  state              Show state dir presence + files");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    let ts = match Tailscale::detect() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("tailscale: {e}");
            exit(1);
        }
    };
    let cfg = TailscaleConfig::new();

    match args[0].as_str() {
        "version" => println!("{}", ts.version().unwrap_or_else(|e| format!("error: {e}"))),
        "status" => match ts.status() {
            Ok(out) => print!("{out}"),
            Err(e) => {
                eprintln!("tailscale: {e}");
                exit(1);
            }
        },
        "up" => {
            let extra: Vec<&str> = args.iter().skip(1).map(String::as_str).collect();
            match ts.up(&extra) {
                Ok(out) => {
                    if !out.is_empty() {
                        print!("{out}");
                    }
                }
                Err(e) => {
                    eprintln!("tailscale: {e}");
                    exit(1);
                }
            }
        }
        "down" => match ts.down() {
            Ok(out) => {
                if !out.is_empty() {
                    print!("{out}");
                }
            }
            Err(e) => {
                eprintln!("tailscale: {e}");
                exit(1);
            }
        },
        "state" => {
            println!("state dir: {}", cfg.state_path.display());
            println!("present:   {}", cfg.state_present());
            match cfg.list_state_files() {
                Ok(files) => {
                    for f in files {
                        println!("  {}", f.display());
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    exit(1);
                }
            }
        }
        _ => usage(),
    }
}
