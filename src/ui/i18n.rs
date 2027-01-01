// Interface localisation. Russian is the source language: `tr("Русский текст")` looks the
// string up in the table of the active language and falls back to the key itself.
// Some keys are shared between screens (e.g. "Прицел" is both the tab and the word itself).
use std::cell::Cell;

mod b1; mod b2; mod b3; mod b4; mod b5; mod b6;

pub struct Lang {
    pub code: &'static str,
    pub name: &'static str,
    pub data: &'static [(&'static str, &'static str)],
}

pub static LANGS: &[Lang] = &[
    Lang { code: "ru", name: "Русский",         data: &[] },
    Lang { code: "en", name: "English",         data: b1::EN },
    Lang { code: "zh", name: "简体中文",         data: b1::ZH },
    Lang { code: "es", name: "Español",         data: b1::ES },
    Lang { code: "hi", name: "हिन्दी",            data: b2::HI },
    Lang { code: "ar", name: "العربية",          data: b2::AR },
    Lang { code: "fr", name: "Français",         data: b2::FR },
    Lang { code: "de", name: "Deutsch",          data: b3::DE },
    Lang { code: "pt", name: "Português",        data: b3::PT },
    Lang { code: "ja", name: "日本語",            data: b3::JA },
    Lang { code: "ko", name: "한국어",            data: b4::KO },
    Lang { code: "it", name: "Italiano",         data: b4::IT },
    Lang { code: "tr", name: "Türkçe",           data: b4::TR },
    Lang { code: "uk", name: "Українська",       data: b5::UK },
    Lang { code: "pl", name: "Polski",           data: b5::PL },
    Lang { code: "id", name: "Bahasa Indonesia", data: b5::ID },
    Lang { code: "nl", name: "Nederlands",       data: b6::NL },
    Lang { code: "vi", name: "Tiếng Việt",       data: b6::VI },
];

thread_local! {
    static CUR: Cell<usize> = Cell::new(0);
}

pub fn set_lang(i: usize) {
    let n = if i < LANGS.len() { i } else { 0 };
    CUR.with(|c| c.set(n));
}
pub fn cur_lang() -> usize { CUR.with(|c| c.get()) }
pub fn lang_name(i: usize) -> &'static str { LANGS.get(i).map(|l| l.name).unwrap_or("Русский") }
pub fn lang_code(i: usize) -> &'static str { LANGS.get(i).map(|l| l.code).unwrap_or("ru") }

pub fn tr(key: &'static str) -> &'static str {
    let i = cur_lang();
    if i == 0 { return key; }
    for &(k, v) in LANGS[i].data {
        if k == key { return v; }
    }
    key
}
