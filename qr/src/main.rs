/* cargo add qrcode */

use qrcode::{QrCode, Color};

fn main() {
    let url = "https://action500.com/";
    let qr = QrCode::new(url).unwrap();

    for y in 0..qr.width() {
        for x in 0..qr.width() {
            if qr[(x, y)] == Color::Dark {
                print!("  ");
            } else {
                print!("██");
            }
        }
        println!();
    }
}
