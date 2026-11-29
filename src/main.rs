use std::fs;
use std::io::Write;
use palette::{LinSrgb, Srgb, Mix};

const SYS_BATTERY_PATH: &str = "/sys/class/power_supply/BAT0/capacity";
const SYS_LED_PATH: &str = "/sys/devices/platform/omen-rgb-keyboard/rgb_zones/all";

fn main() {
    let full = LinSrgb::new(0.0, 1.0, 0.0);
    let empty = LinSrgb::new(1.0, 0.0, 0.0);

    let state = fs::read_to_string(SYS_BATTERY_PATH)
        .expect("Should have been able to read the file");

    let battery_percent: f32 = state.trim().parse().unwrap();
    let battery_color = empty.mix(full, battery_percent / 100.0);

    let battery_color_string = format!("{:x}", Srgb::<u8>::from_linear(battery_color));

    // print!("{}", battery_color_string);

    let _ = set_led_color(battery_color_string);
}

fn set_led_color(color: String) -> Result<(), Box<dyn std::error::Error>> {
    let mut f = fs::File::create(SYS_LED_PATH)?;
    f.write_all(color.as_bytes())?;
    f.sync_all()?;
    Ok(())
}
