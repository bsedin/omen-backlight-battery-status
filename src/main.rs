use std::fs;
use std::io::Write;
use palette::{LinSrgb, Srgb, Mix};

const SYS_BATTERY_PATH: &str = "/sys/class/power_supply/BAT0/capacity";
const SYS_LED_PATH: &str = "/sys/devices/platform/omen-rgb-keyboard/rgb_zones/all";
const COLOR_FULL: &str = "#FF0000";
const COLOR_EMPTY: &str = "#00FF00";

fn main() {
    let color_full = LinSrgb::from_hex(COLOR_FULL).unwrap();
    let color_empty = LinSrgb::from_hex(COLOR_EMPTY).unwrap();

    let state = fs::read_to_string(SYS_BATTERY_PATH)
        .expect("Should have been able to read the file");

    let battery_percent: f32 = state.trim().parse().unwrap();
    let battery_color = color_empty.mix(color_full, battery_percent / 100.0);

    let battery_color_string = format!("{:x}", Srgb::<u8>::from_linear(battery_color));

    // print!("{}", battery_color_string);

    set_led_color(battery_color_string).unwrap();
}

fn set_led_color(color: String) -> Result<(), Box<dyn std::error::Error>> {
    let mut f = fs::File::create(SYS_LED_PATH)?;
    f.write_all(color.as_bytes())?;
    f.sync_all()?;
    Ok(())
}
