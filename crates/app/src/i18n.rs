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
        "Zoom" => "\u{7f29}\u{653e}",
        "Playlist" => "\u{64ad}\u{653e}\u{5217}\u{8868}",
        "Transition" => "\u{8fc7}\u{6e21}",
        "Track" => "\u{66f2}\u{76ee}",
        "Mashups" => "\u{62a1}\u{5408}",
        "Hot Cues" => "\u{70ed}\u{8c03}\u{70b9}",
        "Loop" => "\u{5faa}\u{73af}",
        "Roll" => "\u{6eda}\u{8f6e}",
        "Jump" => "\u{8df3}\u{8f6c}",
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
        "Add a music folder" => "\u{6dfb}\u{52a0}\u{97f3}\u{4e50}\u{6587}\u{4ef6}\u{5939}",
        "Add music folder" => "\u{6dfb}\u{52a0}\u{97f3}\u{6587}\u{4ef6}\u{5939}",
        "Key notation" => "\u{8c03}\u{6027}\u{8868}\u{793a}",
        "Accent colour" => "\u{5f3a}\u{8c03}\u{989c}\u{8272}",
        "Interface size" => "\u{754c}\u{9762}\u{5927}\u{5c0f}",
        "On start" => "\u{542f}\u{52a8}\u{65f6}",
        "Open the home page" => "\u{6253}\u{5f00}\u{9996}\u{9875}",
        "Cue button" => "\u{8c03}\u{548c}\u{94ae}",
        "Hot cue while stopped" => "\u{505c}\u{6b62}\u{65f6}\u{7684}\u{70ed}\u{8c03}",
        "Preview while held" => "\u{6309}\u{4e0b}\u{9884}\u{542c}",
        "Start playing" => "\u{5f00}\u{59cb}\u{64ad}\u{653e}",
        "Park loaded track at" => "\u{52a0}\u{8f7d}\u{66f2}\u{76ee}\u{540e}\u{5b9a}\u{4f4d}\u{5230}",
        "First beat" => "\u{7b2c}\u{4e00}\u{62cd}",
        "Mix-in cue" => "\u{6df7}\u{97f3}\u{5165}\u{70b9}",
        "Start of file" => "\u{6587}\u{4ef6}\u{5f00}\u{5934}",
        "Default pitch range" => "\u{9ed8}\u{8ba4}\u{97f3}\u{9ad8}\u{8303}\u{56f4}",
        "On load" => "\u{52a0}\u{8f7d}\u{65f6}",
        "Keylock on" => "\u{5f00}\u{542f}\u{8c03}\u{6027}\u{9501}\u{5b9a}",
        "Quantize on" => "\u{5f00}\u{542f}\u{91cf}\u{5316}",
        "Sync to master" => "\u{540c}\u{6b65}\u{5230}\u{4e3b}\u{8fbe}",
        "Reset on load" => "\u{52a0}\u{8f7d}\u{65f6}\u{91cd}\u{7f6e}",
        "EQ & filter" => "EQ \u{548c}\u{6ee4}\u{6ce2}",
        "Stems" => "\u{5206}\u{79bb}\u{97f3}\u{8f68}",
        "Key shift" => "\u{8c03}\u{6027}\u{504f}\u{79fb}",
        "Pitch" => "\u{97f3}\u{9ad8}",
        "Crossfader curve" => "\u{53e3}\u{4ea0}\u{5e73}\u{66f2}\u{7ebf}",
        "Channel fader curve" => "\u{901a}\u{9053}\u{63a7}\u{5236}\u{66f2}\u{7ebf}",
        "Linear" => "\u{7ebf}\u{6027}",
        "Smooth" => "\u{5e73}\u{6ed1}",
        "Full" => "\u{5168}\u{94c2}",
        "Cut" => "\u{786c}\u{5207}",
        "Scratch" => "\u{522e}\u{7897}",
        "Auto gain" => "\u{81ea}\u{52a8}\u{589e}\u{76ca}",
        "Match the loudness of every track" => "\u{5339}\u{914d}\u{6bcf}\u{9996}\u{66f2}\u{76ee}\u{7684}\u{54cd}\u{5ea6}",
        "Master limiter" => "\u{4e3b}\u{9650}\u{5236}\u{5668}",
        "On" => "\u{5f00}",
        "ceiling" => "\u{4e0a}\u{9650}",
        "Colours" => "\u{989c}\u{8272}",
        "By stem" => "\u{6309}\u{5206}\u{79bb}\u{97f3}\u{8f68}",
        "By frequency band" => "\u{6309}\u{9891}\u{7387}\u{5e26}",
        "Stem palette" => "\u{5206}\u{79bb}\u{97f3}\u{8f68}\u{914d}\u{8272}",
        "Soft" => "\u{67d4}\u{548c}",
        "Vivid" => "\u{9c9c}\u{8273}",
        "Live waveform zoom" => "\u{76f4}\u{64ad}\u{6ce2}\u{5f62}\u{7f29}\u{653e}",
        "BPM range" => "BPM \u{8303}\u{56f4}",
        "to" => "\u{81f3}",
        "Analysis" => "\u{5206}\u{6790}",
        "Structure" => "\u{7ed3}\u{6784}",
        "Deep structure analysis (All-In-One model)" => "\u{6df1}\u{5ea6}\u{7ed3}\u{6784}\u{5206}\u{6790}\uff08All-In-One \u{6a21}\u{578b}\uff09",
        "Separate automatically" => "\u{81ea}\u{52a8}\u{5206}\u{79bb}",
        "For every imported track (in the background)" => "\u{6240}\u{6709}\u{5bfc}\u{5165}\u{66f2}\u{76ee}\uff08\u{540e}\u{53f0}\u{6267}\u{884c}\uff09",
        "Quality for playback" => "\u{64ad}\u{653e}\u{54c1}\u{8d28}",
        "Quality for export" => "\u{5bfc}\u{51fa}\u{54c1}\u{8d28}",
        "Library" => "\u{97f3}\u{4e50}\u{5e93}",
        "Analyse + separate all tracks" => "\u{5206}\u{6790}\u{5e76}\u{5206}\u{79bb}\u{6240}\u{6709}\u{66f2}\u{76ee}",
        "Re-analyse all (keep stems)" => "\u{91cd}\u{65b0}\u{5206}\u{6790}\u{6240}\u{6709}\u{66f2}\u{76ee}\uff08\u{4fdd}\u{7559}\u{5206}\u{79bb}\u{97f3}\u{8f68}\uff09",
        "Open data folder" => "\u{6253}\u{5f00}\u{6570}\u{636e}\u{6587}\u{4ef6}\u{5939}",
        "Studio (new transitions)" => "\u{5de5}\u{5177}\uff08\u{65b0}\u{8fc7}\u{6e21}\uff09",
        "Default transition" => "\u{9ed8}\u{8ba4}\u{8fc7}\u{6e21}",
        "Transition length" => "\u{8fc7}\u{6e21}\u{957f}\u{5ea6}",
        "bars" => "\u{5c0f}\u{8282}",
        "Keylock in mixes" => "\u{6df7}\u{97f3}\u{4e2d}\u{7684}\u{8c03}\u{6027}\u{9501}\u{5b9a}",
        "Keep the original key when the tempo changes" => "\u{901f}\u{5ea6}\u{53d8}\u{5316}\u{65f6}\u{4fdd}\u{6301}\u{539f}\u{8c03}",
        "Mix export" => "\u{6df7}\u{97f3}\u{5bfc}\u{51fa}",
        "Format" => "\u{683c}\u{5f0f}",
        "Cue sheet" => "Cue \u{8868}",
        "Write a .cue track list next to the mix" => "\u{5728}\u{6df7}\u{97f3}\u{6587}\u{4ef6}\u{65c1}\u{751f}\u{6210} .cue \u{66f2}\u{76ee}\u{5217}\u{8868}",
        "Tail" => "\u{5c3e}\u{97f3}",
        "after the last track" => "\u{6700}\u{540e}\u{4e00}\u{9996}\u{66f2}\u{76ee}\u{540e}",
        "Recording (live)" => "\u{5f55}\u{5236}\uff08\u{76f4}\u{64ad}\uff09",
        "Master" => "\u{4e3b}\u{901a}\u{9053}",
        "Headphones" => "\u{8033}\u{673a}",
        "Preview output" => "\u{9884}\u{542c}\u{8f93}\u{51fa}",
        "Off" => "\u{5173}\u{95ed}",
        "Auto" => "\u{81ea}\u{52a8}",
        "Fast" => "\u{5feb}\u{901f}",
        "High" => "\u{9ad8}",
        "Best" => "\u{6700}\u{4f73}",
        "No mixes yet" => "\u{6682}\u{65e0}\u{6df7}\u{97f3}",
        "Create one on the right, or import your DJ.Studio projects." => "\u{5728}\u{53f3}\u{4fa7}\u{521b}\u{5efa}\u{4e00}\u{4e2a}\uff0c\u{6216}\u{5bfc}\u{5165} DJ.Studio \u{9879}\u{76ee}\u{3002}",
        "New mix" => "\u{65b0}\u{5efa}\u{6df7}\u{97f3}",
        "Mix name, e.g. Friday Warm-up" => "\u{6df7}\u{97f3}\u{540d}\u{79f0}\uff0c\u{4f8b}\u{5982}\u{5468}\u{4e94}\u{70ed}\u{573a}",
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
        "Title" => "\u{6807}\u{9898}",
        "Artist" => "\u{6b4c}\u{624b}",
        "Key" => "\u{8c03}\u{6027}",
        "Nrg" => "\u{80fd}\u{91cf}",
        "Time" => "\u{65f6}\u{957f}",
        "Genre" => "\u{6d41}\u{6d3e}",
        "Status" => "\u{72b6}\u{6001}",
        "not analysed" => "\u{672a}\u{5206}\u{6790}",
        "Stems ready" => "\u{5206}\u{79bb}\u{97f3}\u{8f68}\u{5df2}\u{5c31}\u{7eea}",
        "No stems yet" => "\u{6682}\u{65e0}\u{5206}\u{79bb}\u{97f3}\u{8f68}",
        "tracks" => "\u{66f2}\u{76ee}",
        "cues" => "\u{4e2a}\u{6807}\u{8bb0}",
        "Hold" => "\u{6309}\u{4f4f}",
        "Cue-up-play" => "\u{5339}\u{914d}\u{8c03}\u{64ad}",
        "Stopped: set / preview the cue. Playing: back to the cue and stop." => "\u{505c}\u{6b62}\u{65f6}\u{ff1a}\u{8bbe}\u{7f6e}/\u{9884}\u{542c}\u{5168}\u{8c03}\u{70b9}\u{3002}\u{64ad}\u{653e}\u{65f6}\u{ff1a}\u{8fd4}\u{56de}\u{5168}\u{8c03}\u{70b9}\u{5e76}\u{505c}\u{6b62}",
        "Plays while held, returns on release" => "\u{6309}\u{4f4f}\u{65f6}\u{64ad}\u{653e}\uff0c\u{677e}\u{5f00}\u{65f6}\u{8fd4}\u{56de}",
        "Release starts playback from the cue" => "\u{677e}\u{5f00}\u{65f6}\u{4ece}\u{5168}\u{8c03}\u{70b9}\u{5f00}\u{59cb}\u{64ad}\u{653e}",
        "By stem" => "\u{6309}\u{5206}\u{79bb}\u{97f3}\u{8f68}",
        "By frequency band" => "\u{6309}\u{9891}\u{7387}\u{5e26}",
        "Nrg" => "\u{80fd}\u{91cf}",
        "analysed" => "\u{5df2}\u{5206}\u{6790}",
        "From a playlist\u{2026}" => "\u{6765}\u{81ea}\u{64ad}\u{653e}\u{5217}\u{8868}\u{2026}",
        "Harmonize order (key, tempo, energy)" => "\u{6309}\u{8c03}\u{6027}\u{3001}\u{901f}\u{5ea6}\u{548c}\u{80fd}\u{91cf}\u{6392}\u{5e8f}",
        "Load on deck" => "\u{52a0}\u{8f7d}\u{5230}\u{64ad}\u{653e}\u{53f0}",
        "Add to studio mix" => "\u{6dfb}\u{52a0}\u{5230}\u{5de5}\u{5177}\u{6df7}\u{97f3}",
        "Analyse + separate stems" => "\u{5206}\u{6790}\u{5e76}\u{5206}\u{79bb}\u{97f3}\u{8f68}",
        "\u{1f3a4} Find mashups for the vocals" => "\u{1f3a4} \u{67e5}\u{627e}\u{4eba}\u{58f0}\u{626d}\u{66f2}",
        "Re-analyse (keep stems)" => "\u{91cd}\u{65b0}\u{5206}\u{6790}\uff08\u{4fdd}\u{7559}\u{5206}\u{79bb}\u{97f3}\u{8f68}\uff09",
        "Show in" => "\u{663e}\u{793a}\u{4f4d}\u{7f6e}",
        "Remove from library" => "\u{4ece}\u{97f3}\u{4e50}\u{5e93}\u{79fb}\u{9664}",
        "just now" => "\u{521a}\u{521a}",
        "min ago" => "\u{5206}\u{949f}\u{524d}",
        "h ago" => "\u{5c0f}\u{65f6}\u{524d}",
        "days ago" => "\u{5929}\u{524d}",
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
        "All tracks" => "\u{5168}\u{90e8}\u{66f2}\u{76ee}",
        "Studio" => "\u{5de5}\u{5177}",
        "Playlists" => "\u{64ad}\u{653e}\u{5217}\u{8868}",
        "Mixes" => "\u{6df7}\u{97f3}",
        "Tracks" => "\u{66f2}\u{76ee}",
        "NAME" => "\u{540d}\u{79f0}",
        "TRACKS" => "\u{66f2}\u{76ee}",
        "LENGTH" => "\u{65f6}\u{957f}",
        "EDITED" => "\u{7f16}\u{8f91}\u{65f6}\u{95f4}",
        "Zoom" => "\u{7f29}\u{653e}",
        "Playlist" => "\u{64ad}\u{653e}\u{5217}\u{8868}",
        "Transition" => "\u{8fc7}\u{6e21}",
        "Track" => "\u{66f2}\u{76ee}",
        "Mashups" => "\u{62a1}\u{5408}",
        "Master" => "\u{4e3b}\u{901a}\u{9053}",
        "Hot Cues" => "\u{70ed}\u{8c03}\u{70b9}",
        "Loop" => "\u{5faa}\u{73af}",
        "Roll" => "\u{6eda}\u{8f6e}",
        "Jump" => "\u{8df3}\u{8f6c}",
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
