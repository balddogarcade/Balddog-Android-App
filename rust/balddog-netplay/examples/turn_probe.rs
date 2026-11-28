use std::time::{Duration, Instant};

use balddog_netplay::turn::{TurnClient, TurnConfig};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Uso: turn_probe <turn_username> <turn_password> [host] [port]");
        std::process::exit(1);
    }
    let username = args[1].clone();
    let password = args[2].clone();
    let server_host = args
        .get(3)
        .cloned()
        .unwrap_or_else(|| "turn.cloudflare.com".to_string());
    let server_port = args
        .get(4)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(3478);

    let cfg = TurnConfig {
        server_host,
        server_port,
        username,
        password,
    };

    let mut client_a = TurnClient::allocate(&cfg).expect("Allocate cliente A");
    let mut client_b = TurnClient::allocate(&cfg).expect("Allocate cliente B");
    println!("Relayed A: {}", client_a.relayed_addr());
    println!("Relayed B: {}", client_b.relayed_addr());

    client_a.bind_peer(client_b.relayed_addr());
    client_b.bind_peer(client_a.relayed_addr());
    std::thread::sleep(Duration::from_millis(350));
    let _ = client_a.poll_recv();
    let _ = client_b.poll_recv();

    let payload = b"balddog-turn-probe-ping";
    assert!(client_a.send_to_peer(client_b.relayed_addr(), payload));

    let deadline = Instant::now() + Duration::from_secs(3);
    let mut received = false;
    while Instant::now() < deadline {
        for (from, data) in client_b.poll_recv() {
            if from == client_a.relayed_addr() && data == payload {
                println!(
                    "Loopback TURN exitoso: {} -> {} ({} bytes)",
                    from,
                    client_b.relayed_addr(),
                    data.len()
                );
                received = true;
                break;
            }
        }
        if received {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }

    client_a.deallocate();
    client_b.deallocate();
    assert!(
        received,
        "No se recibió el paquete loopback por Cloudflare TURN"
    );
}
