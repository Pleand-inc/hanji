#![cfg(test)]

use winsafe::co;

use super::buttons::send;

pub fn turn_the_wheel(by: i32) {
    send(co::MOUSEEVENTF::WHEEL, by);
}
