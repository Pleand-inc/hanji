#![cfg(test)]

use std::fs::File;
use std::io::Write;
use std::path::Path;

use hanji_configuration::pipe::order::Order;

use super::stage::Stage;

pub fn send(stage: &Stage, order: &Order) {
    send_the_bytes(stage, &order.message().unwrap());
}

pub fn send_the_bytes(stage: &Stage, message: &[u8]) {
    have_the_app_send(&stage.folder, message);
}

pub fn have_the_app_send(folder: &Path, message: &[u8]) {
    let mut orders = File::options()
        .append(true)
        .open(folder.join("orders"))
        .unwrap();
    orders.write_all(message).unwrap();
}
