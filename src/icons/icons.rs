pub const PLACES: [&str; 12] = [
    "🏔️", "🎪", "🗽", "🌋", "🏖️", "🏞️", "🏜️", "🏝️", "🌆", "🌃", "🌉", "🏙️",
];

// pub const WEATHER: [&str; 12] = [
//     "☀️", "🌤️", "⛅️", "☁️", "🌧️", "⛈️", "❄️", "☃️", "🌫️", "🌪️", "🌬️", "🌀",
// ];

pub const GHOST: &str = "👻";

pub const DIRECTIONS: [&str; 12] = [
    "⬆️", "⬇️", "⬅️", "➡️", "↗️", "↘️", "↙️", "↖️", "↕️", "↔️", "↩️", "↪️",
];

pub const ITEMS: [&str; 22] = [
    "📦", "💵", "⏱️", "🔪", "🔫", "💿", "🗂️", "💾", "📷", "🎥", "🎙️", "🎧", "🧺", "💎", "🧨", "💣",
    "💊", "🧪", "📔", "📚", "✉️", "🗃️",
];

pub fn get_place_icon_by_name(name: &str) -> String {
    let char_sum = name.chars().map(|c| c as u32).sum::<u32>();
    let index = (char_sum % PLACES.len() as u32) as usize;
    PLACES
        .get(index)
        .map(|v| v.to_string())
        .unwrap_or("".to_string())
}

// pub fn get_weather_icon_by_name(name: &str) -> String {
//     let char_sum = name.chars().map(|c| c as u32).sum::<u32>();
//     let index = (char_sum % WEATHER.len() as u32) as usize;
//     WEATHER[index].to_string()
// }

pub fn get_direction_icon_by_name(name: &str) -> String {
    let char_sum = name.chars().map(|c| c as u32).sum::<u32>();
    let index = (char_sum % DIRECTIONS.len() as u32) as usize;
    DIRECTIONS
        .get(index)
        .map(|v| v.to_string())
        .unwrap_or("".to_string())
}

pub fn get_item_icon_by_name(name: &str) -> String {
    let char_sum = name.chars().map(|c| c as u32).sum::<u32>();
    let index = (char_sum % ITEMS.len() as u32) as usize;
    ITEMS
        .get(index)
        .map(|v| v.to_string())
        .unwrap_or("".to_string())
}
