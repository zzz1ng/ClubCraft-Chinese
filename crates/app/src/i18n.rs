use eframe::egui;
use parking_lot::RwLock;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub enum Language {
    #[default]
    Chinese,
    English,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::Chinese, Language::English];

    pub fn label(self) -> &'static str {
        match self {
            Language::Chinese => "\u{4e2d}\u{6587}",
            Language::English => "English",
        }
    }
}

static LANGUAGE: LazyLock<RwLock<Language>> = LazyLock::new(|| RwLock::new(Language::Chinese));

pub fn set_language(language: Language) {
    *LANGUAGE.write() = language;
}

pub fn language() -> Language {
    *LANGUAGE.read()
}

pub fn t(text: &str) -> String {
    if language() == Language::English {
        return text.to_string();
    }
    match text {
        "Home" => "\u{9996}\u{9875}",
        "Library" => "\u{97f3}\u{4e50}\u{5e93}",
        "Studio" => "\u{5de5}\u{5177}",
        "Live" => "\u{76f4}\u{64ad}",
        "Settings" => "\u{8bbe}\u{7f6e}",
        "Settings  \u{2318}," => "\u{8bbe}\u{7f6e}  \u{2318},",
        "Add a music folder" => "\u{6dfb}\u{52a0}\u{97f3}\u{4e50}\u{6587}\u{4ef6}\u{5939}",
        "Add music folder" => "\u{6dfb}\u{52a0}\u{97f3}\u{4e50}\u{6587}\u{4ef6}\u{5939}",
        "Stop" => "\u{505c}\u{6b62}",
        "Recent mixes" => "\u{6700}\u{8fd1}\u{7684}\u{6df7}\u{97f3}",
        "Search mixes" => "\u{641c}\u{7d22}\u{6df7}\u{97f3}",
        "No mixes yet" => "\u{6682}\u{65e0}\u{6df7}\u{97f3}",
        "Good morning" => "\u{65e9}\u{4e0a}\u{597d}",
        "Good afternoon" => "\u{4e0b}\u{5348}\u{597d}",
        "Good evening" => "\u{665a}\u{4e0a}\u{597d}",
        "Create one on the right, or import your DJ.Studio projects." =>
            "\u{5728}\u{53f3}\u{4fa7}\u{521b}\u{5efa}\u{4e00}\u{4e2a}\u{ff0c}\u{6216}\u{5bfc}\u{5165} DJ.Studio \u{9879}\u{76ee}\u{3002}",
        "New mix" => "\u{65b0}\u{5efa}\u{6df7}\u{97f3}",
        "Mix name, e.g. Friday Warm-up" => "\u{6df7}\u{97f3}\u{540d}\u{79f0}\u{ff0c}\u{4f8b}\u{5982}\u{ff1a}\u{5468}\u{4e94}\u{70ed}\u{573a}",
        "Start from" => "\u{521b}\u{5efa}\u{6765}\u{6e90}",
        "Empty" => "\u{7a7a}\u{767d}",
        "Selection" => "\u{5df2}\u{9009}\u{9879}",
        "Auto-build" => "\u{81ea}\u{52a8}\u{751f}\u{6210}",
        "Tracks" => "\u{66f2}\u{76ee}",
        "Harmonize" => "\u{8c03}\u{6027}\u{5339}\u{914d}",
        "Create mix" => "\u{521b}\u{5efa}\u{6df7}\u{97f3}",
        "Open library" => "\u{6253}\u{5f00}\u{97f3}\u{4e50}\u{5e93}",
        "Go live" => "\u{5f00}\u{59cb}\u{76f4}\u{64ad}",
        "All folders" => "\u{5168}\u{90e8}\u{6587}\u{4ef6}\u{5939}",
        "All tracks" => "\u{5168}\u{90e8}\u{66f2}\u{76ee}",
        "Playlists" => "\u{64ad}\u{653e}\u{5217}\u{8868}",
        "Mixes" => "\u{6df7}\u{97f3}",
        "General" => "\u{901a}\u{7528}",
        "Decks" => "\u{6e56}\u{56fe}",
        "Mixer" => "\u{6df7}\u{97f3}\u{53f0}",
        "Audio output" => "\u{97f3}\u{9891}\u{8f93}\u{51fa}",
        "Waveforms" => "\u{6ce2}\u{5f62}",
        "Analysis & stems" => "\u{5206}\u{6790}\u{548c}\u{5206}\u{79bb}",
        "Export & recording" => "\u{5bfc}\u{51fa}\u{548c}\u{5f55}\u{5236}",
        "Controllers (MIDI)" => "\u{63a7}\u{5236}\u{5668} (MIDI)",
        "Interface language" => "\u{754c}\u{9762}\u{8bed}\u{8a00}",
        "English" => "\u{82f1}\u{6587}",
        "\u{4e2d}\u{6587}" => "\u{4e2d}\u{6587}",
        "Close (Esc)" => "\u{5173}\u{95ed} (Esc)",
        "Apply" => "\u{5e94}\u{7528}",
        "Discard changes" => "\u{653e}\u{5f03}\u{66f4}\u{6539}",
        "Device" => "\u{8bbe}\u{5907}",
        "Channels" => "\u{58f0}\u{9053}",
        "Preview" => "\u{9884}\u{542c}",
        "Preview output" => "\u{9884}\u{542c}\u{8f93}\u{51fa}",
        "Rescan devices" => "\u{91cd}\u{65b0}\u{626b}\u{63cf}\u{8bbe}\u{5907}",
        "System default" => "\u{7cfb}\u{7edf}\u{9ed8}\u{8ba4}",
        "Off" => "\u{5173}\u{95ed}",
        "Auto" => "\u{81ea}\u{52a8}",
        "High" => "\u{9ad8}",
        "Best" => "\u{6700}\u{4f73}",
        "Fast" => "\u{5feb}\u{901f}",
        "NAME" => "\u{540d}\u{79f0}",
        "TRACKS" => "\u{66f2}\u{76ee}",
        "LENGTH" => "\u{65f6}\u{957f}",
        "EDITED" => "\u{7f16}\u{8f91}\u{65f6}\u{95f4}",
        _ => text,
    }
    .to_string()
}

pub fn t_static(text: &'static str) -> &'static str {
    if language() == Language::English {
        return text;
    }
    match text {
        "Home" => "\u{9996}\u{9875}",
        "Library" => "\u{97f3}\u{4e50}\u{5e93}",
        "Studio" => "\u{5de5}\u{5177}",
        "Live" => "\u{76f4}\u{64ad}",
        "Settings" => "\u{8bbe}\u{7f6e}",
        "General" => "\u{901a}\u{7528}",
        "Decks" => "\u{6e56}\u{56fe}",
        "Mixer" => "\u{6df7}\u{97f3}\u{53f0}",
        "Audio output" => "\u{97f3}\u{9891}\u{8f93}\u{51fa}",
        "Waveforms" => "\u{6ce2}\u{5f62}",
        "Analysis & stems" => "\u{5206}\u{6790}\u{548c}\u{5206}\u{79bb}",
        "Export & recording" => "\u{5bfc}\u{51fa}\u{548c}\u{5f55}\u{5236}",
        "Controllers (MIDI)" => "\u{63a7}\u{5236}\u{5668} (MIDI)",
        "All folders" => "\u{5168}\u{90e8}\u{6587}\u{4ef6}\u{5939}",
        _ => text,
    }
}

pub fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates = [
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        "/System/Library/Fonts/PingFang.ttc",
        "/Library/Fonts/Arial Unicode.ttf",
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyhbd.ttc",
        r"C:\Windows\Fonts\simsun.ttc",
    ];
    let mut loaded = false;
    for path in candidates {
        if let Ok(data) = std::fs::read(path) {
            fonts.font_data.insert(
                "clubcraft-chinese".to_string(),
                egui::FontData::from_owned(data).into(),
            );
            loaded = true;
            break;
        }
    }
    if loaded {
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().insert(0, "clubcraft-chinese".to_string());
        }
        ctx.set_fonts(fonts);
    }
}
