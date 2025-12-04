mod hci_socket;
mod hci_parser;
mod hci_adapter;
mod hci_controller;

use std::io;
use hci_controller::HciController;

const SCAN_TIME_MS: u64 = 10000;

fn main() {
    let mut controller = HciController::new(true).unwrap();
    controller.start_scanning(SCAN_TIME_MS).unwrap();
}
