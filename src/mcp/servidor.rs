use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

pub fn escuchar(puerto: u16, responder: impl Fn(&str) -> Option<String> + Send + 'static) -> std::io::Result<()> {
    let escucha = TcpListener::bind(("127.0.0.1", puerto))?;
    std::thread::spawn(move || {
        for conexion in escucha.incoming() {
            let Ok(conexion) = conexion else { continue };
            let _ = atender(conexion, &responder);
        }
    });
    Ok(())
}

fn atender(conexion: TcpStream, responder: &impl Fn(&str) -> Option<String>) -> std::io::Result<()> {
    let mut lector = BufReader::new(conexion.try_clone()?);
    let mut primera = String::new();
    lector.read_line(&mut primera)?;
    let mut largo = 0;
    loop {
        let mut linea = String::new();
        if lector.read_line(&mut linea)? == 0 || linea == "\r\n" {
            break;
        }
        if let Some((nombre, valor)) = linea.split_once(':')
            && nombre.trim().eq_ignore_ascii_case("content-length")
        {
            largo = valor.trim().parse().unwrap_or(0);
        }
    }
    let mut cuerpo = vec![0; largo];
    lector.read_exact(&mut cuerpo)?;
    let cuerpo = String::from_utf8_lossy(&cuerpo);
    let respuesta = if !primera.starts_with("POST") {
        "HTTP/1.1 405 Method Not Allowed\r\nAllow: POST\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
    } else {
        match responder(&cuerpo) {
            Some(json) => format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}", json.len()),
            None => "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
        }
    };
    let mut escritor = conexion;
    escritor.write_all(respuesta.as_bytes())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn contesta_con_lo_que_diga_responder() {
        escuchar(8799, |c| Some(format!("{{\"recibi\":{}}}", c.len()))).unwrap();
        let mut c = TcpStream::connect(("127.0.0.1", 8799)).unwrap();
        let cuerpo = r#"{"hola":"µ"}"#;
        write!(c, "POST /mcp HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{cuerpo}", cuerpo.len()).unwrap();
        let mut todo = String::new();
        c.read_to_string(&mut todo).unwrap();
        assert!(todo.starts_with("HTTP/1.1 200"), "{todo}");
        assert!(todo.ends_with("{\"recibi\":13}"), "{todo}");
    }
}
