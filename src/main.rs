use std::io::{BufRead, BufReader, Read};

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    mac: String
}

fn main() {
    let args = Args::parse();
    let mut mac_address = vec![];
    if args.mac.contains(":") {
        mac_address = args.mac.split(":").collect::<Vec<&str>>();
    } else if args.mac.contains("-") {
        mac_address = args.mac.split("-").collect::<Vec<&str>>();
    }

    if mac_address.len() == 0 {
        println!("Invalid MAC address");
        return;
    }

    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{}/mac_prefixes.txt", root);
    let mac_prefixes = std::fs::File::open(path).unwrap_or_else(|_| panic!("Make sure mac_prefixes file exists"));
    let file_reader = BufReader::new(mac_prefixes);

    let oui = &mac_address[..3].iter().map(|byte| byte.to_ascii_uppercase()).collect::<Vec<String>>().join("");

    for line in file_reader.lines() {
        if let Ok(line) = line {
            if line.starts_with(oui) {
                let vendor = line.split(" ").collect::<Vec<&str>>()[1..].join(" ");
                println!("{} {}", args.mac, vendor);
                return;
            }
        }
    }
}
