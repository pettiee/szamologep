//! Gombos, ablakos számológép Rust nyelven (egui / eframe).
//!
//! Egérrel a gombokra kattintva vagy a billentyűzettel is használható:
//! számok, + - * / ^ % ( ), Enter = egyenlő, Backspace = törlés, Esc = minden törlése.

// Windowson ne nyíljon mellé parancssori ablak (Macen nincs hatása).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod kalkulator;

use eframe::egui::{self, Color32, CornerRadius, RichText, Vec2};

// Színek
const HATTER: Color32 = Color32::from_rgb(28, 28, 30);
const SZAM_GOMB: Color32 = Color32::from_rgb(58, 58, 60);
const FUGGVENY_GOMB: Color32 = Color32::from_rgb(110, 110, 115);
const MUVELET_GOMB: Color32 = Color32::from_rgb(255, 149, 0);
const HALVANY_SZOVEG: Color32 = Color32::from_rgb(150, 150, 155);
const HIBA_SZOVEG: Color32 = Color32::from_rgb(255, 105, 97);

/// A gombok elrendezése soronként.
const GOMBOK: [[&str; 4]; 6] = [
    ["C", "⌫", "(", ")"],
    ["√", "x²", "^", "÷"],
    ["7", "8", "9", "×"],
    ["4", "5", "6", "−"],
    ["1", "2", "3", "+"],
    ["π", "0", ".", "="],
];

#[derive(Default)]
struct Szamologep {
    /// A beírt kifejezés, úgy, ahogy a kijelzőn látszik (pl. "12 × (3 + 4)").
    kifejezes: String,
    /// Az előző számítás, kicsiben a kijelző tetején (pl. "12 × 7 =").
    elozo: String,
    /// Az utolsó eredmény (a kifejezésekben `ans`-ként is elérhető).
    ans: f64,
    /// Igaz, ha épp egy eredmény látszik a kijelzőn.
    eredmeny_latszik: bool,
    /// Hibaüzenet, ha az utolsó számítás nem sikerült.
    hiba: Option<String>,
}

/// A kijelzőn látszó jeleket átalakítja a számolómotor számára érthető alakra.
fn motornak(kifejezes: &str) -> String {
    kifejezes
        .replace('×', "*")
        .replace('÷', "/")
        .replace('−', "-")
        .replace('√', "gyok")
        .replace('π', "pi")
}

fn muveleti_jel(s: &str) -> bool {
    matches!(s, "+" | "−" | "×" | "÷" | "^" | "%" | "x²" | ")")
}

impl Szamologep {
    /// Egy gomb (vagy billentyű) lenyomásának kezelése.
    fn nyom(&mut self, gomb: &str) {
        self.hiba = None;

        match gomb {
            "C" => {
                *self = Szamologep {
                    ans: self.ans,
                    ..Default::default()
                };
            }
            "⌫" => {
                if self.eredmeny_latszik {
                    self.kifejezes.clear();
                } else {
                    // a "√(" egyben törlődjön
                    if self.kifejezes.ends_with("√(") {
                        self.kifejezes.pop();
                    }
                    self.kifejezes.pop();
                }
                self.eredmeny_latszik = false;
            }
            "=" => self.kiszamol(),
            _ => {
                // Eredmény után új szám új számítást kezd,
                // műveleti jel viszont az eredménnyel folytatja.
                if self.eredmeny_latszik && !muveleti_jel(gomb) {
                    self.kifejezes.clear();
                }
                self.eredmeny_latszik = false;
                match gomb {
                    "√" => self.kifejezes.push_str("√("),
                    "x²" => self.kifejezes.push_str("^2"),
                    _ => self.kifejezes.push_str(gomb),
                }
            }
        }
    }

    fn kiszamol(&mut self) {
        if self.kifejezes.is_empty() || self.eredmeny_latszik {
            return;
        }
        match kalkulator::evaluate(&motornak(&self.kifejezes), self.ans) {
            Ok(ertek) => {
                self.elozo = format!("{} =", szep(&self.kifejezes));
                self.kifejezes = kalkulator::format_number(ertek);
                self.ans = ertek;
                self.eredmeny_latszik = true;
            }
            Err(uzenet) => self.hiba = Some(uzenet),
        }
    }

    /// Menet közbeni előnézet: a még be nem fejezett kifejezés értéke.
    fn elonezet(&self) -> Option<String> {
        if self.eredmeny_latszik || self.kifejezes.is_empty() {
            return None;
        }
        // egyetlen szám beírásakor nincs mit előre mutatni
        if self.kifejezes.chars().all(|c| c.is_ascii_digit() || c == '.') {
            return None;
        }
        kalkulator::evaluate(&motornak(&self.kifejezes), self.ans)
            .ok()
            .map(kalkulator::format_number)
    }

    /// A billentyűzet kezelése.
    fn billentyuzet(&mut self, ctx: &egui::Context) {
        let esemenyek = ctx.input(|i| i.events.clone());
        for esemeny in esemenyek {
            match esemeny {
                egui::Event::Text(szoveg) => {
                    for c in szoveg.chars() {
                        let gomb = match c {
                            '0'..='9' => c.to_string(),
                            '.' => ".".into(),
                            '+' => "+".into(),
                            '-' => "−".into(),
                            '*' | 'x' | 'X' => "×".into(),
                            '/' | ':' => "÷".into(),
                            '^' | '%' | '(' | ')' => c.to_string(),
                            '=' => "=".into(),
                            'p' | 'P' => "π".into(),
                            'g' | 'G' => "√".into(),
                            _ => continue,
                        };
                        self.nyom(&gomb);
                    }
                }
                egui::Event::Key {
                    key, pressed: true, ..
                } => match key {
                    egui::Key::Enter => self.nyom("="),
                    egui::Key::Backspace => self.nyom("⌫"),
                    egui::Key::Escape | egui::Key::Delete => self.nyom("C"),
                    _ => {}
                },
                // Cmd+C: az aktuális szám/kifejezés vágólapra másolása
                egui::Event::Copy => ctx.copy_text(self.kifejezes.clone()),
                _ => {}
            }
        }
    }
}

/// Ezres tagolás vesszővel a számok egész részében: 1234567.891 → 1,234,567.891
fn tagol(szoveg: &str) -> String {
    fn szamot_tagol(szam: &str, ki: &mut String) {
        let (egesz, tort) = match szam.find('.') {
            Some(i) => szam.split_at(i),
            None => (szam, ""),
        };
        let n = egesz.len();
        for (i, c) in egesz.chars().enumerate() {
            if i > 0 && (n - i) % 3 == 0 {
                ki.push(',');
            }
            ki.push(c);
        }
        ki.push_str(tort);
    }

    let mut ki = String::new();
    let mut szam = String::new();
    for c in szoveg.chars() {
        if c.is_ascii_digit() || c == '.' {
            szam.push(c);
        } else {
            szamot_tagol(&szam, &mut ki);
            szam.clear();
            ki.push(c);
        }
    }
    szamot_tagol(&szam, &mut ki);
    ki
}

/// Szóközök a műveleti jelek köré és ezres tagolás, hogy a kijelzőn jól olvasható legyen.
fn szep(kifejezes: &str) -> String {
    tagol(&szokozol(kifejezes))
}

fn szokozol(kifejezes: &str) -> String {
    let mut ki = String::new();
    for (i, c) in kifejezes.chars().enumerate() {
        // a negatív előjel elejére vagy zárójel után nem kell szóköz
        let elojel = c == '−'
            && (i == 0 || matches!(ki.trim_end().chars().last(), Some('(' | '^')));
        if matches!(c, '+' | '−' | '×' | '÷') && !elojel {
            ki.push(' ');
            ki.push(c);
            ki.push(' ');
        } else {
            ki.push(c);
        }
    }
    ki
}

/// Túl hosszú szövegből csak a vége látszik.
fn rovidit(szoveg: &str, max: usize) -> String {
    let n = szoveg.chars().count();
    if n <= max {
        szoveg.to_string()
    } else {
        let veg: String = szoveg.chars().skip(n - max + 1).collect();
        format!("…{}", veg)
    }
}

impl eframe::App for Szamologep {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.billentyuzet(&ctx);

        egui::Frame::new()
            .fill(HATTER)
            .inner_margin(14.0)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                let res = 8.0; // távolság a gombok között
                let szelesseg = ui.available_width();

                // ---- Kijelző ----
                ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(rovidit(&self.elozo, 34))
                            .size(17.0)
                            .color(HALVANY_SZOVEG),
                    );

                    let fo_szoveg = if self.kifejezes.is_empty() {
                        "0".to_string()
                    } else {
                        szep(&self.kifejezes)
                    };
                    // hosszabb szövegnél kisebb betűméret
                    let hossz = fo_szoveg.chars().count();
                    let meret = if hossz <= 10 {
                        46.0
                    } else if hossz <= 16 {
                        32.0
                    } else {
                        24.0
                    };
                    ui.label(
                        RichText::new(rovidit(&fo_szoveg, 22))
                            .size(meret)
                            .color(Color32::WHITE),
                    );

                    let also = if let Some(hiba) = &self.hiba {
                        RichText::new(hiba).color(HIBA_SZOVEG)
                    } else if let Some(elonezet) = self.elonezet() {
                        RichText::new(format!("= {}", elonezet)).color(HALVANY_SZOVEG)
                    } else {
                        RichText::new(" ")
                    };
                    ui.label(also.size(17.0));
                });

                ui.add_space(10.0);

                // ---- Gombok ----
                let sorok = GOMBOK.len() as f32;
                let gomb_sz = (szelesseg - 3.0 * res) / 4.0;
                let gomb_m = ((ui.available_height() - (sorok - 1.0) * res) / sorok).max(40.0);

                ui.spacing_mut().item_spacing = Vec2::splat(res);
                let mut lenyomott = None;
                for sor in GOMBOK {
                    ui.horizontal(|ui| {
                        for felirat in sor {
                            let (hatter, szoveg_szin) = match felirat {
                                "÷" | "×" | "−" | "+" | "=" => (MUVELET_GOMB, Color32::WHITE),
                                "C" | "⌫" | "(" | ")" | "√" | "x²" | "^" => {
                                    (FUGGVENY_GOMB, Color32::WHITE)
                                }
                                _ => (SZAM_GOMB, Color32::WHITE),
                            };
                            let gomb = egui::Button::new(
                                RichText::new(felirat).size(26.0).color(szoveg_szin),
                            )
                            .fill(hatter)
                            .corner_radius(CornerRadius::same(14));
                            if ui.add_sized([gomb_sz, gomb_m], gomb).clicked() {
                                lenyomott = Some(felirat);
                            }
                        }
                    });
                }
                if let Some(felirat) = lenyomott {
                    self.nyom(felirat);
                }
            });
    }
}

fn main() -> eframe::Result {
    let opciok = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Számológép")
            .with_inner_size([340.0, 560.0])
            .with_min_inner_size([280.0, 460.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Számológép",
        opciok,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(Szamologep::default()))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gepel(gombok: &[&str]) -> Szamologep {
        let mut sz = Szamologep::default();
        for g in gombok {
            sz.nyom(g);
        }
        sz
    }

    #[test]
    fn egyszeru_szamolas() {
        let sz = gepel(&["1", "2", "+", "3", "×", "4", "="]);
        assert_eq!(sz.kifejezes, "24");
        assert_eq!(sz.elozo, "12 + 3 × 4 =");
    }

    #[test]
    fn eredmeny_utan_folytatas_es_uj_szamitas() {
        let sz = gepel(&["5", "×", "5", "=", "−", "5", "="]);
        assert_eq!(sz.kifejezes, "20");
        let sz = gepel(&["5", "×", "5", "=", "7"]);
        assert_eq!(sz.kifejezes, "7");
    }

    #[test]
    fn gyok_negyzet_pi_es_torles() {
        assert_eq!(gepel(&["√", "1", "6", ")", "="]).kifejezes, "4");
        assert_eq!(gepel(&["3", "x²", "="]).kifejezes, "9");
        assert_eq!(gepel(&["1", ".", "5", "÷", "2", "="]).kifejezes, "0.75");
        assert_eq!(gepel(&["√", "⌫", "9"]).kifejezes, "9");
        assert_eq!(gepel(&["1", "2", "C"]).kifejezes, "");
    }

    #[test]
    fn ezres_tagolas() {
        assert_eq!(szep("1234567.891+1000"), "1,234,567.891 + 1,000");
        assert_eq!(szep("999×0.12345"), "999 × 0.12345");
        assert_eq!(szep("−1234"), "−1,234");
        let sz = gepel(&["1", "2", "3", "4", "×", "1", "0", "0", "0", "="]);
        assert_eq!(szep(&sz.kifejezes), "1,234,000");
        assert_eq!(sz.elozo, "1,234 × 1,000 =");
    }

    #[test]
    fn negativ_es_hiba() {
        assert_eq!(gepel(&["−", "3", "×", "2", "="]).kifejezes, "-6");
        assert_eq!(gepel(&["2", "−", "8", "=", "×", "2", "="]).kifejezes, "-12");
        let sz = gepel(&["1", "÷", "0", "="]);
        assert_eq!(sz.hiba.as_deref(), Some("Nullával nem lehet osztani."));
        assert_eq!(sz.kifejezes, "1÷0");
    }
}
