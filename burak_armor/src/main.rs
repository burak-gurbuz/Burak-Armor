#![windows_subsystem = "windows"] // Siyah terminali gizler

use eframe::egui;
use num_bigint::{BigInt, BigUint, RandomBits, Sign};
use num_traits::{One, Zero};
use rand::Rng;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::str::FromStr;

// --- MATEMATİK MOTORU ---
fn mod_inverse(a: &BigInt, m: &BigInt) -> Option<BigInt> {
    let mut t = BigInt::zero();
    let mut newt = BigInt::one();
    let mut r = m.clone();
    let mut newr = a.clone();

    while !newr.is_zero() {
        let quotient = &r / &newr;
        let temp_t = t.clone() - &quotient * &newt;
        t = newt;
        newt = temp_t;
        let temp_r = r.clone() - &quotient * &newr;
        r = newr;
        newr = temp_r;
    }
    if r > BigInt::one() { return None; }
    if t < BigInt::zero() { t = t + m; }
    Some(t)
}

// --- ARAYÜZ (GUI) YAPISI ---
struct BurakArmorApp {
    durum_mesaji: String,
    guvenli_sil: bool, 
}

impl Default for BurakArmorApp {
    fn default() -> Self {
        Self {
            durum_mesaji: "Sisteme Hos Geldin Usta! Kasa hazir.".to_owned(),
            guvenli_sil: false, 
        }
    }
}

// 1. DÜZELTME: eframe::App sadece update'i barındırır
impl eframe::App for BurakArmorApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        #[allow(deprecated)] // 2. DÜZELTME: O gıcık sarı uyarıyı susturur
        egui::CentralPanel::default().show(ctx, |ui| {
            self.ui(ui, frame); // Çizim motoruna paslar
        });
    }
}

// Arayüz Çizimi ve İşlemler Kendi Evinde
impl BurakArmorApp {
    // 3. DÜZELTME: ui fonksiyonunu kendi yerine aldık
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.heading("🛡️ BURAK ARMOR - Kuantum Zirhi");
        ui.separator();

        ui.add_space(10.0);
        
        ui.checkbox(&mut self.guvenli_sil, "🔥 Sifreledikten Sonra Orijinal Dosyayi Tamamen Yok Et (Ogutucu)");
        ui.add_space(5.0);

        ui.horizontal(|ui_yatay| {
            if ui_yatay.button("🔒 Dosya Kilitle").clicked() {
                self.sifrele_ui();
            }
            if ui_yatay.button("🔓 Kasadan Cikar").clicked() {
                self.desifre_ui();
            }
        });

        ui.add_space(20.0);
        ui.separator();
        ui.label(egui::RichText::new(&self.durum_mesaji).color(egui::Color32::YELLOW));
    }

    fn kasa_klasorunu_hazirla(&self) -> PathBuf {
        let mut kasa_yolu = std::env::current_exe().unwrap();
        kasa_yolu.pop(); 
        kasa_yolu.push("BURAK_KASA");
        if !kasa_yolu.exists() {
            fs::create_dir(&kasa_yolu).unwrap_or_default();
        }
        kasa_yolu
    }

    fn dosyayi_ogut(&self, dosya_yolu: &Path) {
        if let Ok(metadata) = fs::metadata(dosya_yolu) {
            let boyut = metadata.len();
            if let Ok(mut dosya) = OpenOptions::new().write(true).open(dosya_yolu) {
                let sifirlar = vec![0u8; 4096];
                let mut kalan = boyut;
                while kalan > 0 {
                    let yazilacak = if kalan > 4096 { 4096 } else { kalan as usize };
                    let _ = dosya.write_all(&sifirlar[..yazilacak]);
                    kalan -= yazilacak as u64;
                }
                let _ = dosya.sync_all(); 
            }
            let _ = fs::remove_file(dosya_yolu);
        }
    }

    fn sifrele_ui(&mut self) {
        if let Some(yol) = rfd::FileDialog::new().pick_file() {
            self.durum_mesaji = "Motor calisiyor, zirhlaniyor...".to_string();
            
            let n_str = match fs::read_to_string("burak_public.key") {
                Ok(s) => s,
                Err(_) => { self.durum_mesaji = "ARIZA: burak_public.key ayni klasorde yok!".to_string(); return; }
            };
            
            let n = BigUint::from_str(n_str.trim()).unwrap_or_default();
            let e_exp = BigUint::from(65537u32);

            let veri = match fs::read(&yol) {
                Ok(v) => v,
                Err(_) => { self.durum_mesaji = "ARIZA: Dosya okunamadi!".to_string(); return; }
            };

            let mut sifreli_veri = String::with_capacity(veri.len() * 2);
            let mut rng = rand::thread_rng();

            for chunk in veri.chunks(4096) {
                let mut m = BigUint::from_bytes_be(chunk);
                let gurultu: BigUint = rng.sample(RandomBits::new(256));
                m = (m << 256) + gurultu; 
                let c = m.modpow(&e_exp, &n);
                sifreli_veri.push_str(&format!("{}\n", c));
            }

            let mut kasa_yolu = self.kasa_klasorunu_hazirla();
            let orijinal_isim = yol.file_name().unwrap().to_string_lossy();
            kasa_yolu.push(format!("{}.zirh", orijinal_isim));

            if fs::write(&kasa_yolu, sifreli_veri).is_ok() {
                if self.guvenli_sil {
                    self.dosyayi_ogut(&yol);
                    self.durum_mesaji = format!("BASARILI: Kilitlendi ve orijinal dosya OĞÜTÜLDÜ!\nKasa: {}", kasa_yolu.display());
                } else {
                    self.durum_mesaji = format!("BASARILI: Dosya Kasaya eklendi!\nKasa: {}", kasa_yolu.display());
                }
            } else {
                self.durum_mesaji = "ARIZA: Zirhli dosya kasaya yazilamadi!".to_string();
            }
        }
    }

    fn desifre_ui(&mut self) {
        if let Some(yol) = rfd::FileDialog::new().add_filter("Zirhli Dosya", &["zirh"]).pick_file() {
            self.durum_mesaji = "Lutfen Kontak Anahtarini (Private Key) goster usta...".to_string();

            if let Some(key_yolu) = rfd::FileDialog::new().add_filter("Anahtar", &["key"]).pick_file() {
                self.durum_mesaji = "Anahtar dogrulaniyor, kilit aciliyor...".to_string();

                let priv_str = match fs::read_to_string(&key_yolu) {
                    Ok(s) => s,
                    Err(_) => { self.durum_mesaji = "ARIZA: Anahtar okunamadi!".to_string(); return; }
                };

                let lines: Vec<&str> = priv_str.lines().collect();
                if lines.len() < 2 {
                    self.durum_mesaji = "ARIZA: Secilen anahtar dosyasi bozuk veya gecersiz!".to_string(); return;
                }

                let p = BigUint::from_str(lines[0]).unwrap_or_default();
                let q = BigUint::from_str(lines[1]).unwrap_or_default();
                let n = &p * &q;

                let phi = (p - BigUint::one()) * (q - BigUint::one());
                let e_exp = BigInt::from(65537);
                let phi_int = BigInt::from_biguint(Sign::Plus, phi);
                
                let d_int = match mod_inverse(&e_exp, &phi_int) {
                    Some(val) => val,
                    None => { self.durum_mesaji = "ARIZA: Matematiksel ters anahtar uretilemedi!".to_string(); return; }
                };
                let d = d_int.to_biguint().unwrap();

                let sifreli_icerik = match fs::read_to_string(&yol) {
                    Ok(s) => s,
                    Err(_) => { self.durum_mesaji = "ARIZA: Zirhli dosya okunamadi!".to_string(); return; }
                };
                
                let mut cozulen_baytlar = Vec::new();

                for satir in sifreli_icerik.lines() {
                    if satir.trim().is_empty() { continue; }
                    let c = BigUint::from_str(satir.trim()).unwrap_or_default();
                    let m_padded = c.modpow(&d, &n);
                    let m: BigUint = m_padded >> 256usize; 
                    cozulen_baytlar.append(&mut m.to_bytes_be());
                }

                let mut cikti_yolu = self.kasa_klasorunu_hazirla();
                let orijinal_isim = yol.file_stem().unwrap().to_str().unwrap(); 
                cikti_yolu.push(format!("cozuldu_{}", orijinal_isim));

                if fs::write(&cikti_yolu, &cozulen_baytlar).is_ok() {
                    self.durum_mesaji = format!("BASARILI: Kasa acildi!\n{}", cikti_yolu.display());
                } else {
                    self.durum_mesaji = "ARIZA: Cozulen dosya diske yazilamadi!".to_string();
                }
            } else {
                self.durum_mesaji = "IPTAL: Anahtar gosterilmedigi icin kasa acilmadi.".to_string();
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([550.0, 220.0])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Burak Armor",
        options,
        // 4. DÜZELTME: Ok() sarımını kaldırdık, saf Box yolluyoruz
        Box::new(|_cc| Box::new(BurakArmorApp::default())),
    )
}