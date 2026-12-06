use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

const PUERTO: u16 = 8765;

struct Servidor(Child);

impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = Command::new("kill")
            .args(["-TERM", "--", &format!("-{}", self.0.id())])
            .status();
        crate::app::anotar_hijo(format!("-{}", self.0.id()), false);
        let _ = self.0.wait();
    }
}

fn programa() -> PathBuf {
    std::env::var_os("MUSIM_TTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default())
                .join("Proyectos/qwen-tts/env/bin/pocket-tts")
        })
}

fn url(ruta: &str) -> String {
    format!("http://127.0.0.1:{PUERTO}{ruta}")
}

fn arrancar() -> Option<Servidor> {
    let hijo = Command::new(programa())
        .args([
            "serve",
            "--language",
            "spanish",
            "--host",
            "127.0.0.1",
            "--port",
            &PUERTO.to_string(),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .ok()?;
    crate::app::anotar_hijo(format!("-{}", hijo.id()), true);
    let servidor = Servidor(hijo);
    let limite = Instant::now() + Duration::from_secs(90);
    while Instant::now() < limite {
        if ureq::get(&url("/health"))
            .timeout(Duration::from_secs(1))
            .call()
            .is_ok()
        {
            return Some(servidor);
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    None
}

pub fn para_leer(texto: &str) -> String {
    let mut fin = texto.len();
    let mut frases = 0;
    let letras: Vec<(usize, char)> = texto.char_indices().collect();
    for (k, (i, c)) in letras.iter().enumerate() {
        let sigue_espacio = letras.get(k + 1).is_none_or(|(_, s)| s.is_whitespace());
        if matches!(c, '.' | '!' | '?') && sigue_espacio {
            frases += 1;
            if frases == 2 {
                fin = i + c.len_utf8();
                break;
            }
        }
    }
    let mut t = texto[..fin].to_string();
    for (de, a) in [
        ("kΩ", " kiloohms"),
        ("Ω", " ohms"),
        (" mA", " miliamperes"),
        ("mA", " miliamperes"),
        (" µF", " microfaradios"),
        (" uF", " microfaradios"),
        (" nF", " nanofaradios"),
        (" kHz", " kilohertz"),
        (" Hz", " hertz"),
        (" W", " watts"),
        (" V", " volts"),
    ] {
        t = t.replace(de, a);
    }
    t.replace("**", "").trim().to_string()
}

fn sintetizar(texto: &str) -> Option<PathBuf> {
    let frontera = "musimfrontera7f3a";
    let cuerpo = format!(
        "--{frontera}\r\nContent-Disposition: form-data; name=\"text\"\r\n\r\n{texto}\r\n--{frontera}--\r\n"
    );
    let respuesta = ureq::post(&url("/tts"))
        .timeout(Duration::from_secs(120))
        .set(
            "Content-Type",
            &format!("multipart/form-data; boundary={frontera}"),
        )
        .send_bytes(cuerpo.as_bytes())
        .ok()?;
    let mut wav = Vec::new();
    std::io::Read::read_to_end(&mut respuesta.into_reader(), &mut wav).ok()?;
    let ruta = std::env::temp_dir().join(format!("musim-voz-{}.wav", std::process::id()));
    std::fs::write(&ruta, wav).ok()?;
    Some(ruta)
}

fn reproducir(ruta: &PathBuf) {
    for reproductor in ["pw-play", "paplay", "aplay"] {
        if Command::new(reproductor)
            .arg(ruta)
            .status()
            .is_ok_and(|s| s.success())
        {
            return;
        }
    }
}

pub fn preparar() -> Sender<String> {
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        let servidor = arrancar();
        if let (Some(_servidor), Ok(texto)) = (servidor, rx.recv()) {
            let texto = para_leer(&texto);
            if !texto.is_empty()
                && let Some(wav) = sintetizar(&texto)
            {
                reproducir(&wav);
                let _ = std::fs::remove_file(wav);
            }
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_unidades_en_palabras_y_solo_dos_frases() {
        let t = para_leer("Pasan 69.8 mA por R1 de 330Ω. La salida es 7.52 V. Esto ya no se lee.");
        assert_eq!(
            t,
            "Pasan 69.8 miliamperes por R1 de 330 ohms. La salida es 7.52 volts."
        );
    }
}

fn entero(n: u64) -> String {
    const UNIDADES: [&str; 30] = [
        "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece", "catorce",
        "quince", "dieciséis", "diecisiete", "dieciocho", "diecinueve", "veinte", "veintiuno", "veintidós", "veintitrés", "veinticuatro",
        "veinticinco", "veintiséis", "veintisiete", "veintiocho", "veintinueve",
    ];
    const DECENAS: [&str; 10] = ["", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"];
    const CENTENAS: [&str; 10] = [
        "", "ciento", "doscientos", "trescientos", "cuatrocientos", "quinientos", "seiscientos", "setecientos", "ochocientos", "novecientos",
    ];
    match n {
        0..=29 => UNIDADES[n as usize].to_string(),
        30..=99 if n.is_multiple_of(10) => DECENAS[(n / 10) as usize].to_string(),
        30..=99 => format!("{} y {}", DECENAS[(n / 10) as usize], UNIDADES[(n % 10) as usize]),
        100 => "cien".to_string(),
        101..=999 if n.is_multiple_of(100) => CENTENAS[(n / 100) as usize].to_string(),
        101..=999 => format!("{} {}", CENTENAS[(n / 100) as usize], entero(n % 100)),
        1000..=999_999 => {
            let miles = if n / 1000 == 1 {
                "mil".to_string()
            } else {
                let delante = entero(n / 1000);
                let delante = match delante.strip_suffix("uno") {
                    Some(base) if base.ends_with("veinti") => format!("{base}ún"),
                    Some(base) => format!("{base}un"),
                    None => delante,
                };
                format!("{delante} mil")
            };
            if n.is_multiple_of(1000) { miles } else { format!("{miles} {}", entero(n % 1000)) }
        }
        _ => n.to_string(),
    }
}

fn numero(texto: &str) -> String {
    let partes: Vec<&str> = texto.split(',').collect();
    let miles = partes.len() > 1 && partes[0].len() <= 3 && partes[1..].iter().all(|p| p.len() == 3 && p.chars().all(|c| c.is_ascii_digit()));
    let limpio = if miles { texto.replace(',', "") } else { texto.replace(',', ".") };
    let Ok(x) = limpio.parse::<f64>() else {
        return texto.to_string();
    };
    if x >= 1e6 || !x.is_finite() {
        return texto.to_string();
    }
    let decimales = (2 - x.abs().max(1e-9).log10().floor() as i32).clamp(0, 3) as usize;
    let redondo = format!("{x:.decimales$}");
    let redondo = if redondo.contains('.') { redondo.trim_end_matches('0').trim_end_matches('.') } else { &redondo };
    match redondo.split_once('.') {
        None => entero(redondo.parse().unwrap_or(0)),
        Some((e, d)) => {
            let ceros = d.len() - d.trim_start_matches('0').len();
            let resto = d.trim_start_matches('0');
            let mut dicho = format!("{} punto", entero(e.parse().unwrap_or(0)));
            for _ in 0..ceros {
                dicho.push_str(" cero");
            }
            format!("{dicho} {}", entero(resto.parse().unwrap_or(0)))
        }
    }
}

pub fn para_hablar(texto: &str, piezas: &[(String, &str)]) -> String {
    let unidad = |u: &str| match u {
        "Ω" | "ohm" | "ohms" => Some("ohms"),
        "A" => Some("amperes"),
        "V" => Some("volts"),
        "W" => Some("watts"),
        "F" => Some("faradios"),
        "H" => Some("henrios"),
        "Hz" => Some("hertz"),
        "" => Some(""),
        _ => None,
    };
    let prefijo = |p: &str| match p {
        "meg" | "M" => Some("mega"),
        "k" | "K" => Some("kilo"),
        "m" => Some("mili"),
        "u" | "µ" | "μ" => Some("micro"),
        "n" => Some("nano"),
        "p" => Some("pico"),
        "" => Some(""),
        _ => None,
    };
    let palabra = |w: &str| -> String {
        if let Some((nombre, tipo)) = piezas.iter().find(|(n, _)| n.eq_ignore_ascii_case(w)) {
            let cifra: String = nombre.chars().skip_while(|c| !c.is_ascii_digit()).collect();
            let tipo = match *tipo {
                "LED" => "LED".to_string(),
                "Amp. operacional" => "amplificador".to_string(),
                otro => otro.split_whitespace().next().unwrap_or(otro).to_lowercase(),
            };
            return if cifra.is_empty() { tipo } else { format!("{tipo} {}", numero(&cifra)) };
        }
        if w == "Ω" {
            return "ohms".into();
        }
        if !w.is_empty() && !w.starts_with(|c: char| c.is_ascii_digit()) && w.chars().count() <= 3 && !matches!(w, "m" | "A") {
            for k in (0..w.len()).filter(|k| w.is_char_boundary(*k)) {
                let (p, u) = w.split_at(k);
                if let (Some(p), Some(u)) = (prefijo(p), unidad(u)) && !u.is_empty() {
                    return format!("{p}{u}");
                }
            }
        }
        let fin = w.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).unwrap_or(w.len());
        if fin == 0 || !w.starts_with(|c: char| c.is_ascii_digit()) {
            return w.to_string();
        }
        let (num, resto) = w.split_at(fin);
        for corte in (0..=resto.len()).rev().filter(|k| resto.is_char_boundary(*k)) {
            let (p, u) = resto.split_at(corte);
            if let (Some(p), Some(u)) = (prefijo(p), unidad(u)) {
                return format!("{} {p}{u}", numero(num)).trim_end().to_string();
            }
        }
        w.to_string()
    };
    let mut salida = String::new();
    let mut actual = String::new();
    let mut previo_numero = false;
    for c in texto.chars().chain(std::iter::once(' ')) {
        if c.is_alphanumeric() || matches!(c, 'Ω' | 'µ' | 'μ' | '.' | ',') {
            actual.push(c);
            continue;
        }
        let limpio = actual.trim_end_matches(['.', ',']);
        let cola = &actual[limpio.len()..];
        let tras_numero = salida.trim_end().ends_with(|c: char| c.is_alphabetic()) && previo_numero;
        if limpio == "A" && tras_numero {
            salida.push_str("amperes");
        } else {
            salida.push_str(&palabra(limpio));
        }
        if !limpio.is_empty() {
            previo_numero = limpio.starts_with(|c: char| c.is_ascii_digit());
        }
        salida.push_str(cola);
        actual.clear();
        salida.push(c);
    }
    salida.pop();
    salida
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nombres_y_unidades_se_leen_como_palabras() {
        let piezas = [("R2".to_string(), "Resistencia"), ("D1".to_string(), "LED"), ("V1".to_string(), "Fuente DC"), ("C10".to_string(), "Capacitor")];
        assert_eq!(para_hablar("Cambié R2 a 10kΩ.", &piezas), "Cambié resistencia dos a diez kiloohms.");
        assert_eq!(para_hablar("Por D1 pasan 9.53mA y V1 da 5V", &piezas), "Por LED uno pasan nueve punto cincuenta y tres miliamperes y fuente uno da cinco volts");
        assert_eq!(para_hablar("c10 con 100n, listo", &piezas), "capacitor diez con cien nano, listo");
        assert_eq!(para_hablar("El corte es 1.59kHz (R3)", &piezas), "El corte es uno punto cincuenta y nueve kilohertz (R3)");
        assert_eq!(para_hablar("330 Ω", &piezas), "trescientos treinta ohms");
        assert_eq!(para_hablar("R2 se ajustó a 1.6206 kΩ para 15 mA.", &piezas), "resistencia dos se ajustó a uno punto sesenta y dos kiloohms para quince miliamperes.");
        assert_eq!(para_hablar("0.025 W y 1500 Ω", &piezas), "cero punto cero veinticinco watts y mil quinientos ohms");
        assert_eq!(para_hablar("A la R2 le llegan 25 V", &piezas), "A la resistencia dos le llegan veinticinco volts");
        assert_eq!(para_hablar("1,500 Ω", &piezas), "mil quinientos ohms");
        assert_eq!(para_hablar("pasan 0.05 A", &piezas), "pasan cero punto cero cinco amperes");
        assert_eq!(para_hablar("21000 Ω y 101000 Ω", &piezas), "veintiún mil ohms y ciento un mil ohms");
        assert_eq!(para_hablar("1,5 V", &piezas), "uno punto cinco volts");
    }
}
