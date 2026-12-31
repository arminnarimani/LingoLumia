use std::path::Path;

#[derive(Clone)]
pub struct Settings {
    pub size: i32,
    pub opacity: u8,
    pub color: u32,
    pub text_color: u32,
    pub background: u32,
    pub font: String,
    pub font_size: i32,
    pub word_font_size: i32,
    pub primary_font_size: i32,
    pub secondary_font_size: i32,
    pub details_font_size: i32,
    pub show_pronunciation: bool,
    pub show_example: bool,
    pub x: i32,
    pub y: i32,
    pub hotkey: String,
    pub theme: String,
    pub style: String,
    pub shape: String,
    pub startup: bool,
    pub en_fa: bool,
    pub fa_en: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            size: 38, opacity: 92, color: 0xB9A7FF,
            text_color: 0xF5EFFF, background: 0x25222C,
            font: "Vazir".to_owned(), font_size: 17,
            word_font_size: 16, primary_font_size: 23, secondary_font_size: 16, details_font_size: 15,
            show_pronunciation: true, show_example: true, x: 1200, y: 260,
            hotkey: "Ctrl+Shift+Space".to_owned(), theme: "Dark".to_owned(),
            style: "Liquid Glass".to_owned(), shape: "Round".to_owned(),
            startup: true, en_fa: true, fa_en: true,
        }
    }
}

impl Settings {
    pub fn load(data_dir: &Path) -> Self {
        let mut settings = Self::default();
        let Ok(contents) = std::fs::read_to_string(data_dir.join("settings.ini")) else { return settings; };
        for line in contents.lines() {
            let Some((key, value)) = line.split_once('=') else { continue; };
            let value = value.trim();
            match key.trim() {
                "size" => if let Ok(v) = value.parse::<i32>() { settings.size = v.clamp(28, 64); },
                "opacity" => if let Ok(v) = value.parse::<u8>() { settings.opacity = v.clamp(35, 100); },
                "color" => if let Some(v) = parse_color(value) { settings.color = v; },
                "text_color" => if let Some(v) = parse_color(value) { settings.text_color = v; },
                "background" => if let Some(v) = parse_color(value) { settings.background = v; },
                "font" => if !value.is_empty() && value.len() <= 48 { settings.font = value.to_owned(); },
                "font_size" => if let Ok(v) = value.parse::<i32>() { settings.font_size = v.clamp(12, 30); },
                "word_font_size" => if let Ok(v) = value.parse::<i32>() { settings.word_font_size = v.clamp(12, 36); },
                "primary_font_size" => if let Ok(v) = value.parse::<i32>() { settings.primary_font_size = v.clamp(14, 42); },
                "secondary_font_size" => if let Ok(v) = value.parse::<i32>() { settings.secondary_font_size = v.clamp(12, 36); },
                "details_font_size" => if let Ok(v) = value.parse::<i32>() { settings.details_font_size = v.clamp(11, 30); },
                "show_pronunciation" => settings.show_pronunciation = value != "false",
                "show_example" => settings.show_example = value != "false",
                "x" => if let Ok(v) = value.parse::<i32>() { settings.x = v; },
                "y" => if let Ok(v) = value.parse::<i32>() { settings.y = v; },
                "hotkey" => if !value.is_empty() && value.len() <= 48 { settings.hotkey = value.to_owned(); },
                "theme" => if ["System", "Light", "Dark"].contains(&value) { settings.theme = value.to_owned(); },
                "style" => if ["Liquid Glass", "Soft", "Classic"].contains(&value) { settings.style = value.to_owned(); },
                "shape" => if ["Round", "Circle"].contains(&value) { settings.shape = value.to_owned(); },
                "startup" => settings.startup = value == "true",
                "en_fa" => settings.en_fa = value != "false",
                "fa_en" => settings.fa_en = value != "false",
                _ => {}
            }
        }
        settings
    }

    pub fn save(&self, data_dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(data_dir)?;
        std::fs::write(data_dir.join("settings.ini"), format!(
            "size={}\nopacity={}\ncolor=#{:06X}\ntext_color=#{:06X}\nbackground=#{:06X}\nfont={}\nfont_size={}\nword_font_size={}\nprimary_font_size={}\nsecondary_font_size={}\ndetails_font_size={}\nshow_pronunciation={}\nshow_example={}\nx={}\ny={}\nhotkey={}\ntheme={}\nstyle={}\nshape={}\nstartup={}\nen_fa={}\nfa_en={}\n",
            self.size, self.opacity, self.color & 0x00ff_ffff,
            self.text_color & 0x00ff_ffff, self.background & 0x00ff_ffff,
            self.font, self.font_size, self.word_font_size, self.primary_font_size, self.secondary_font_size,
            self.details_font_size, self.show_pronunciation, self.show_example,
            self.x, self.y, self.hotkey, self.theme, self.style, self.shape,
            self.startup, self.en_fa, self.fa_en
        ))
    }
}

pub fn parse_color(value: &str) -> Option<u32> {
    let value = value.trim().trim_start_matches('#');
    if value.len() != 6 { return None; }
    u32::from_str_radix(value, 16).ok()
}
