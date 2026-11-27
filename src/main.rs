mod hid;

use anyhow::Result;
use hid::discovery::{HidInterfaceInfo, find_f75_devices, list_all_devices};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("info") | None => {
            let show_all = args.iter().any(|arg| arg == "--all");
            run_info(show_all)
        }
        Some("--help" | "-h") => {
            print_usage();
            Ok(())
        }
        Some(other) => {
            eprintln!("Unknown command: {other}");
            print_usage();
            Ok(())
        }
    }
}

fn print_usage() {
    println!("f75 - EPOMAKER x AULA F75 MAX TUI/CLI (Phase 0 HID discovery)");
    println!();
    println!("Usage:");
    println!("  f75 info          List detected AULA F75 MAX HID interfaces");
    println!("  f75 info --all    List all HID interfaces visible on this system");
}

fn run_info(show_all: bool) -> Result<()> {
    if show_all {
        let devices = list_all_devices()?;
        print_devices("All HID interfaces", &devices);
        return Ok(());
    }

    let matches = find_f75_devices()?;
    if matches.is_empty() {
        println!("No AULA F75 MAX candidate HID interfaces found.");
        println!("Tip: run `cargo run -- info --all` to inspect every HID device on the system.");
    } else {
        print_devices("AULA F75 MAX candidate HID interfaces", &matches);
    }

    Ok(())
}

fn print_devices(heading: &str, devices: &[HidInterfaceInfo]) {
    println!("{heading} ({} found):", devices.len());
    println!(
        "{:<8} {:<8} {:<10} {:<8} {:<5} {:<24} {:<16} Hint",
        "VID", "PID", "UsagePage", "Usage", "If#", "Product", "Path"
    );
    println!("{}", "-".repeat(110));

    for dev in devices {
        let product = dev.product.as_deref().unwrap_or("-");
        println!(
            "0x{:04X}   0x{:04X}   0x{:04X}     0x{:04X}   {:<5} {:<24} {:<16} {}",
            dev.vendor_id,
            dev.product_id,
            dev.usage_page,
            dev.usage,
            dev.interface_number,
            product,
            dev.path,
            dev.channel_hint()
        );
    }
}
