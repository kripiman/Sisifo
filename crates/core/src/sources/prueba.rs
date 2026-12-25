//! Portal de mentira para las pruebas de las fuentes.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

/// Direccion de un servidor local que responde a cada ruta el estado y el cuerpo que da `responder`;
/// con un 302 el cuerpo es el destino.
pub(crate) fn servidor(responder: impl Fn(&str) -> (u16, String) + Send + 'static) -> String {
    let escucha = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", escucha.local_addr().unwrap());
    std::thread::spawn(move || {
        for conexion in escucha.incoming() {
            let mut conexion = conexion.unwrap();
            let mut lineas = BufReader::new(&conexion).lines().map_while(Result::ok);
            let pedido = lineas.next().unwrap_or_default();
            lineas.find(String::is_empty);
            let (estado, cuerpo) = responder(pedido.split(' ').nth(1).unwrap_or_default());
            let (destino, cuerpo) = match estado {
                302 => (format!("Location: {cuerpo}\r\n"), String::new()),
                _ => (String::new(), cuerpo),
            };
            let largo = cuerpo.len();
            let _ = write!(
                conexion,
                "HTTP/1.1 {estado} X\r\n{destino}Content-Length: {largo}\r\nConnection: close\r\n\r\n{cuerpo}"
            );
        }
    });
    base
}
