use serde::{Deserialize, Serialize};
use std::sync::Arc as arc;
use std::time::Duration as duration;
use tokio::net::UdpSocket as udp_socket;
use tokio::sync::Mutex as mutex;

const WORK_TIME: u32 = 1500; // 25min
const BREAK_TIME: u32 = 300; // 5min

#[derive(Serialize, Deserialize, Debug, Clone)]
struct pomodoro_state_t {
    mode: String,
    state: String,
    seconds_left: u32,
}

impl pomodoro_state_t {
    // tick tack
    fn tick(&mut self) {
        if self.state != "running" {
            return;
        }

        if self.seconds_left > 0 {
            self.seconds_left -= 1;
        }

        if self.seconds_left == 0 {
            self.state = "finished".to_string();
        }
    }

    fn handle_flip(&mut self) {
        match self.state.as_str() {
            "finished" => {
                if self.mode == "work" {
                    self.mode = "break".to_string();
                    self.seconds_left = BREAK_TIME;
                } else {
                    self.mode = "work".to_string();
                    self.seconds_left = WORK_TIME;
                }
                self.state = "running".to_string();
            }
            "running" => {
                self.state = "paused".to_string();
            }
            "paused" => {
                self.state = "running".to_string();
            }
            _ => {}
        }
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let state = arc::new(mutex::new(pomodoro_state_t {
        mode: "work".to_string(),
        state: "paused".to_string(),
        seconds_left: WORK_TIME,
    }));

    let socket_addr = "0.0.0.0:50005";
    let socket = match udp_socket::bind(socket_addr).await {
        Ok(s) => {
            println!("Server started. Listening on {}", socket_addr);
            arc::new(s)
        }
        Err(e) => {
            eprintln!("Failed to bind UDP socket: {}", e);
            return Err(e);
        }
    };

    socket
        .set_broadcast(true)
        .expect("set_broadcast call failed.");

    // sub routine -- pomodoro timer
    let state_timer = arc::clone(&state);
    let socket_broadcast = arc::clone(&socket);
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(duration::from_secs(1));
        let broadcast_addr = "255.255.255.255:50006";

        loop {
            interval.tick().await;
            let mut s = state_timer.lock().await;
            s.tick();

            let msg = serde_json::to_string(&*s).unwrap();
            let _ = socket_broadcast
                .send_to(msg.as_bytes(), broadcast_addr)
                .await;
        }
    });

    // main routine -- receive udp packet
    let mut buf = [0u8; 1024];
    loop {
        let (len, addr) = socket.recv_from(&mut buf).await?;
        let packet = String::from_utf8_lossy(&buf[..len]);
        let mut s = state.lock().await;

        if packet.contains("flip") {
            s.handle_flip();
            println!("Flip! New Mode: {}, State: {}", s.mode, s.state);
        } else if packet.contains("sync") {
            // sync request
            let response = serde_json::to_string(&*s).unwrap();
            let _ = socket.send_to(response.as_bytes(), addr).await;
        }
    }
}
