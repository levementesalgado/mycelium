// MQTT 3.1.1 mínimo, QoS 0, sem dependência externa.
// Publica e assina um tópico. TLS, QoS 1/2 e autenticação ficam fora,
// declarados na documentação para não fingir suporte completo.
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

fn encode_len(mut n: usize, out: &mut Vec<u8>) {
    loop {
        let mut b = (n % 128) as u8;
        n /= 128;
        if n > 0 { b |= 0x80; }
        out.push(b);
        if n == 0 { break; }
    }
}
fn encode_str(s: &str, out: &mut Vec<u8>) {
    out.extend_from_slice(&(s.len() as u16).to_be_bytes());
    out.extend_from_slice(s.as_bytes());
}
pub fn connect_packet(client_id: &str, keep_alive_s: u16) -> Vec<u8> {
    let mut body = Vec::new();
    encode_str("MQTT", &mut body);
    body.push(4); // MQTT 3.1.1
    body.push(0x02); // clean session
    body.extend_from_slice(&keep_alive_s.to_be_bytes());
    encode_str(client_id, &mut body);
    let mut packet = vec![0x10];
    encode_len(body.len(), &mut packet);
    packet.extend(body);
    packet
}
pub fn publish_packet(topic: &str, payload: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    encode_str(topic, &mut body);
    body.extend_from_slice(payload);
    let mut packet = vec![0x30]; // PUBLISH QoS 0
    encode_len(body.len(), &mut packet);
    packet.extend(body);
    packet
}
pub fn subscribe_packet(topic: &str, packet_id: u16) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(&packet_id.to_be_bytes());
    encode_str(topic, &mut body);
    body.push(0); // QoS 0
    let mut packet = vec![0x82];
    encode_len(body.len(), &mut packet);
    packet.extend(body);
    packet
}
fn read_packet(stream: &mut TcpStream) -> anyhow::Result<(u8, Vec<u8>)> {
    let mut first = [0u8; 1];
    stream.read_exact(&mut first)?;
    let mut len = 0usize;
    let mut multiplier = 1usize;
    loop {
        let mut b = [0u8; 1];
        stream.read_exact(&mut b)?;
        len += (b[0] & 0x7f) as usize * multiplier;
        if b[0] & 0x80 == 0 { break; }
        multiplier *= 128;
        anyhow::ensure!(multiplier <= 128 * 128 * 128, "remaining length MQTT inválido");
    }
    let mut body = vec![0u8; len];
    stream.read_exact(&mut body)?;
    Ok((first[0], body))
}
pub struct MqttClient { stream: TcpStream }
impl MqttClient {
    pub fn connect(host: &str, port: u16, client_id: &str) -> anyhow::Result<Self> {
        let mut stream = TcpStream::connect((host, port))?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        stream.write_all(&connect_packet(client_id, 60))?;
        let (kind, body) = read_packet(&mut stream)?;
        anyhow::ensure!(kind == 0x20 && body.len() >= 2 && body[1] == 0, "CONNACK recusado: tipo={kind:#x} corpo={body:?}");
        Ok(Self { stream })
    }
    pub fn publish(&mut self, topic: &str, payload: &[u8]) -> anyhow::Result<()> {
        self.stream.write_all(&publish_packet(topic, payload))?;
        Ok(())
    }
    pub fn subscribe_one(&mut self, topic: &str) -> anyhow::Result<(String, Vec<u8>)> {
        self.stream.write_all(&subscribe_packet(topic, 1))?;
        let (kind, _) = read_packet(&mut self.stream)?;
        anyhow::ensure!(kind == 0x90, "SUBACK inesperado: {kind:#x}");
        let (kind, body) = read_packet(&mut self.stream)?;
        anyhow::ensure!(kind & 0xf0 == 0x30 && body.len() >= 2, "PUBLISH esperado, veio {kind:#x}");
        let topic_len = u16::from_be_bytes([body[0], body[1]]) as usize;
        anyhow::ensure!(body.len() >= 2 + topic_len, "PUBLISH truncado");
        let topic = String::from_utf8_lossy(&body[2..2 + topic_len]).into_owned();
        Ok((topic, body[2 + topic_len..].to_vec()))
    }
    pub fn disconnect(mut self) {
        let _ = self.stream.write_all(&[0xe0, 0x00]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pacotes_mqtt() {
        assert_eq!(connect_packet("mycelium", 60)[0], 0x10);
        let p = publish_packet("micelio/sinal", b"42");
        assert_eq!(p[0], 0x30);
        assert!(p.windows(13).any(|w| w == b"micelio/sinal"));
        assert_eq!(subscribe_packet("micelio/#", 7)[0], 0x82);
        let mut v = Vec::new(); encode_len(321, &mut v); assert_eq!(v, vec![0xc1, 0x02]);
    }
}
