use std::rc::Rc;

use build_rs::input::{cargo_cfg_feature, cargo_cfg_target_arch};

#[derive(Debug)]
enum SearchError {
    NoneFound,
    TooMany,
}

// TODO: better rewrite of this
fn get_bootloader() -> Result<Rc<str>, SearchError> {
    let mut bootloader: Option<Rc<str>> = None;

    for feature in cargo_cfg_feature() {
        match feature.get(..6) {
            Some("bootp_") => {
                if bootloader == None {
                    bootloader = Some(feature.get(6..).unwrap().into());
                } else {
                    return Err(SearchError::TooMany);
                }
            }
            _ => {}
        }
    }

    match bootloader {
        Some(bootloader) => Ok(bootloader),
        None => Err(SearchError::NoneFound),
    }
}

fn main() {
    let arch = cargo_cfg_target_arch();

    let bootloader = match get_bootloader() {
        Ok(bootloader) => bootloader,
        Err(SearchError::NoneFound) => {
            println!("cargo::error=No bootloader protocol specified");
            return;
        }
        Err(SearchError::TooMany) => {
            println!("cargo::error=Multiple bootloader protocols specified");
            return;
        }
    };

    // TODO: should respond to bootp_* features and the target_arch cfg
    println!("cargo::rustc-link-arg=-Tlink/{arch}/{bootloader}.ld");
    println!("cargo::rerun-if-changed=link/{arch}/{bootloader}.ld");
}
