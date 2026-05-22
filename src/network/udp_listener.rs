use std::net::SocketAddr;
use std::sync::Arc;
use std::thread;

use socket2::{Domain, Protocol, Socket, Type};
use tokio::sync::mpsc;

use super::config::NetworkConfig;
use super::statistics::NetworkStats;

pub struct UdpListenerHandle {
    pub stats: Arc<NetworkStats>,
    pub running: Arc<std::sync::atomic::AtomicBool>,
    pub thread_handle: Option<thread::JoinHandle<()>>,
}

pub struct RawPacket {
    pub data: Vec<u8>,
    pub source: SocketAddr,
}

pub fn start_udp_listener(
    config: NetworkConfig,
) -> Result<(mpsc::Receiver<RawPacket>, UdpListenerHandle), Box<dyn std::error::Error + Send + Sync>>
{
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;

    socket.set_reuse_address(true)?;
    socket.set_broadcast(config.broadcast_mode)?;

    if let Err(e) = socket.set_recv_buffer_size(config.buffer_size) {
        log::warn!("设置接收缓冲区大小失败: {} (非致命错误)", e);
    }

    let addr: SocketAddr = config.addr().parse()?;
    socket.bind(&addr.into())?;

    socket.set_nonblocking(true)?;

    let std_socket: std::net::UdpSocket = socket.into();
    let std_socket = Arc::new(std_socket);

    let (tx, rx) = mpsc::channel(2048);
    let stats = Arc::new(NetworkStats::new());
    let running = Arc::new(std::sync::atomic::AtomicBool::new(true));

    let stats_clone = stats.clone();
    let running_clone = running.clone();
    let socket_clone = std_socket.clone();

    log::info!("开始监听UDP {}:{}", config.host, config.port);

    let thread_handle = thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                log::error!("创建tokio运行时失败: {}", e);
                running_clone.store(false, std::sync::atomic::Ordering::Relaxed);
                return;
            }
        };

        rt.block_on(async move {
            let tokio_socket = match socket_clone.as_ref().try_clone() {
                Ok(s) => match tokio::net::UdpSocket::from_std(s) {
                    Ok(s) => s,
                    Err(e) => {
                        log::error!("转换socket失败: {}", e);
                        running_clone.store(false, std::sync::atomic::Ordering::Relaxed);
                        return;
                    }
                },
                Err(e) => {
                    log::error!("克隆socket失败: {}", e);
                    running_clone.store(false, std::sync::atomic::Ordering::Relaxed);
                    return;
                }
            };

            let mut buf = vec![0u8; 65535];

            while running_clone.load(std::sync::atomic::Ordering::Relaxed) {
                tokio::select! {
                    result = tokio_socket.recv_from(&mut buf) => {
                        match result {
                            Ok((len, addr)) => {
                                stats_clone.record_packet(len);
                                let data = buf[..len].to_vec();
                                let packet = RawPacket { data, source: addr };
                                if tx.send(packet).await.is_err() {
                                    log::warn!("接收通道已关闭");
                                    break;
                                }
                            }
                            Err(e) => {
                                if e.kind() != std::io::ErrorKind::WouldBlock {
                                    log::error!("接收数据错误: {}", e);
                                }
                            }
                        }
                    }
                    _ = tokio::time::sleep(std::time::Duration::from_millis(1)) => {}
                }
            }

            running_clone.store(false, std::sync::atomic::Ordering::Relaxed);
            log::info!("UDP监听已停止");
        });
    });

    let handle = UdpListenerHandle {
        stats,
        running,
        thread_handle: Some(thread_handle),
    };

    Ok((rx, handle))
}
