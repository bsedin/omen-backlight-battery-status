use std::fs;
use std::io::Write;
use palette::{LinSrgb, Srgb, Mix};

const SYS_BATTERY_PATH: &str = "/sys/class/power_supply/BAT0/capacity";
const SYS_LED_PATH: &str = "/sys/devices/platform/omen-rgb-keyboard/rgb_zones/all";
const COLOR_FULL: &str = "#00FF00";
const COLOR_HALF: &str = "#FFBD00";
const COLOR_EMPTY: &str = "#850000";

fn main() {
    let state = fs::read_to_string(SYS_BATTERY_PATH)
        .expect("Should have been able to read the file");

    let battery_percent: u8 = state.trim().parse().unwrap();
    let battery_rate = f32::from(battery_percent) / 100.0;
    let led_color = calculate_color_from_battery_rate(battery_rate);

    set_led_color(led_color).unwrap();
}

fn set_led_color(color: String) -> Result<(), Box<dyn std::error::Error>> {
    let mut f = fs::File::create(SYS_LED_PATH)?;
    f.write_all(color.as_bytes())?;
    f.sync_all()?;
    Ok(())
}

fn calculate_color_from_battery_rate(rate: f32) -> String {
    let color_full = LinSrgb::from_hex(COLOR_FULL).unwrap();
    let color_half = LinSrgb::from_hex(COLOR_HALF).unwrap();
    let color_empty = LinSrgb::from_hex(COLOR_EMPTY).unwrap();

    let result_color;

    if rate >= 0.5 {
        result_color = color_half.mix(color_full, (rate - 0.5) * 2.0);
    } else {
        result_color = color_empty.mix(color_half, if rate <= 0.1 { 0.0 } else { rate * 2.0 });
    }

    format!("{:x}", Srgb::<u8>::from_linear(result_color))
}
