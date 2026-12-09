#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxItemKind {
    Apt,
    ShellScript,
    DockerStack,
}

#[derive(Debug, Clone)]
pub struct LinuxItem {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub kind: LinuxItemKind,
    pub desktop_default: bool,
    pub server_default: bool,
    pub port_hint: &'static str,
    pub desc: &'static str,
    pub apt_pkgs: &'static [&'static str],
    pub install_script: &'static str,
}

pub fn linux_catalog() -> Vec<LinuxItem> {
    vec![
        // 1. Desktop & Media (APT)
        LinuxItem {
            id: "chromium",
            name: "Chromium Browser",
            category: "1. Desktop & Media (APT)",
            kind: LinuxItemKind::Apt,
            desktop_default: true,
            server_default: false,
            port_hint: "GUI",
            desc: "GPU-accelerated Chromium web browser configured as the default XFCE browser with Adreno 530 flags.",
            apt_pkgs: &["chromium"],
            install_script: r#"
mkdir -p /etc/chromium.d
echo 'export CHROMIUM_FLAGS="$CHROMIUM_FLAGS --no-first-run --disable-dev-shm-usage"' > /etc/chromium.d/sp8096-flags
mkdir -p /home/pod/.config/xfce4
printf 'WebBrowser=chromium\n' > /home/pod/.config/xfce4/helpers.rc
chown -R pod:pod /home/pod/.config/xfce4
"#,
        },
        LinuxItem {
            id: "vlc",
            name: "VLC Media Player",
            category: "1. Desktop & Media (APT)",
            kind: LinuxItemKind::Apt,
            desktop_default: true,
            server_default: false,
            port_hint: "GUI",
            desc: "Full-featured local and network media player with ALSA HDMI audio support.",
            apt_pkgs: &["vlc"],
            install_script: "",
        },
        LinuxItem {
            id: "kodi",
            name: "Kodi Media Center",
            category: "1. Desktop & Media (APT)",
            kind: LinuxItemKind::Apt,
            desktop_default: false,
            server_default: false,
            port_hint: "GUI / 10-ft TV",
            desc: "Open-source living-room media center with remote-friendly 10-foot interface.",
            apt_pkgs: &["kodi"],
            install_script: "",
        },
        LinuxItem {
            id: "mpv-ytdlp",
            name: "MPV + yt-dlp",
            category: "1. Desktop & Media (APT)",
            kind: LinuxItemKind::Apt,
            desktop_default: false,
            server_default: false,
            port_hint: "GUI / CLI",
            desc: "Lightweight hardware-friendly video player paired with yt-dlp for direct stream playback.",
            apt_pkgs: &["mpv", "yt-dlp"],
            install_script: "",
        },
        LinuxItem {
            id: "retroarch",
            name: "RetroArch",
            category: "1. Desktop & Media (APT)",
            kind: LinuxItemKind::Apt,
            desktop_default: false,
            server_default: false,
            port_hint: "GUI / OpenGL",
            desc: "Multi-system retro gaming frontend running on Mesa freedreno Adreno 530.",
            apt_pkgs: &["retroarch"],
            install_script: "",
        },
        LinuxItem {
            id: "libreoffice",
            name: "LibreOffice Suite",
            category: "1. Desktop & Media (APT)",
            kind: LinuxItemKind::Apt,
            desktop_default: false,
            server_default: false,
            port_hint: "GUI",
            desc: "Full offline office suite (Writer, Calc, Impress) for desktop use.",
            apt_pkgs: &["libreoffice"],
            install_script: "",
        },
        LinuxItem {
            id: "bluetooth-audio",
            name: "Bluetooth + Audio Tools",
            category: "1. Desktop & Media (APT)",
            kind: LinuxItemKind::Apt,
            desktop_default: true,
            server_default: false,
            port_hint: "hci0 / ALSA",
            desc: "BlueZ, Blueman tray manager, QCA ROME firmware, and ALSA utilities for Bluetooth + HDMI audio.",
            apt_pkgs: &["bluez", "blueman", "firmware-atheros", "alsa-utils"],
            install_script: "systemctl enable --now bluetooth || true",
        },

        // 2. System & Networking
        LinuxItem {
            id: "docker-engine",
            name: "Docker CE + Compose v2",
            category: "2. System & Networking",
            kind: LinuxItemKind::ShellScript,
            desktop_default: false,
            server_default: true,
            port_hint: "Daemon",
            desc: "Official Docker CE + Compose v2 plugin (zstd OCI support for Home Assistant & Swarm; auto-installed if any Docker Stack is checked).",
            apt_pkgs: &["ca-certificates", "curl", "gnupg"],
            install_script: "",
        },
        LinuxItem {
            id: "tailscale",
            name: "Tailscale VPN",
            category: "2. System & Networking",
            kind: LinuxItemKind::ShellScript,
            desktop_default: true,
            server_default: true,
            port_hint: "Mesh VPN",
            desc: "Zero-config WireGuard mesh VPN from official tailscale.com repo (run 'sudo tailscale up' to link).",
            apt_pkgs: &["curl", "ca-certificates"],
            install_script: "command -v tailscale >/dev/null 2>&1 || curl -fsSL https://tailscale.com/install.sh | sh",
        },
        LinuxItem {
            id: "cockpit",
            name: "Cockpit Web Console",
            category: "2. System & Networking",
            kind: LinuxItemKind::Apt,
            desktop_default: false,
            server_default: true,
            port_hint: ":9090",
            desc: "Browser-based Linux system monitor, terminal, service manager, and storage console.",
            apt_pkgs: &["cockpit"],
            install_script: "systemctl enable --now cockpit.socket || true",
        },
        LinuxItem {
            id: "syncthing",
            name: "Syncthing",
            category: "2. System & Networking",
            kind: LinuxItemKind::Apt,
            desktop_default: false,
            server_default: false,
            port_hint: ":8384",
            desc: "Decentralized peer-to-peer file synchronization across your LAN or Tailscale network.",
            apt_pkgs: &["syncthing"],
            install_script: "systemctl enable --now syncthing@pod || true",
        },
        LinuxItem {
            id: "samba",
            name: "Samba SMB File Server",
            category: "2. System & Networking",
            kind: LinuxItemKind::Apt,
            desktop_default: false,
            server_default: false,
            port_hint: "SMB :445",
            desc: "Share folders on the Pod over Windows/macOS network file sharing.",
            apt_pkgs: &["samba"],
            install_script: "systemctl enable --now smbd || true",
        },
        LinuxItem {
            id: "cli-tools",
            name: "CLI Power Tools (btop, tmux, git)",
            category: "2. System & Networking",
            kind: LinuxItemKind::Apt,
            desktop_default: true,
            server_default: true,
            port_hint: "CLI",
            desc: "btop, htop, tmux, git, curl, vim, i2c-tools, and pciutils for everyday administration.",
            apt_pkgs: &["btop", "htop", "tmux", "git", "curl", "vim", "i2c-tools", "pciutils"],
            install_script: "",
        },

        // 3. Docker Stacks (1-Click Compose into ~/stacks/)
        LinuxItem {
            id: "portainer",
            name: "Portainer CE",
            category: "3. Docker Stacks (~/stacks/)",
            kind: LinuxItemKind::DockerStack,
            desktop_default: false,
            server_default: true,
            port_hint: ":9000 / :9443",
            desc: "Web UI for managing Docker containers, compose stacks, images, and logs.",
            apt_pkgs: &[],
            install_script: r#"
mkdir -p /home/pod/stacks/portainer
cat > /home/pod/stacks/portainer/docker-compose.yml <<'YAML'
services:
  portainer:
    image: portainer/portainer-ce:latest
    container_name: portainer
    restart: unless-stopped
    ports:
      - "9000:9000"
      - "9443:9443"
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
      - ./data:/data
YAML
chown -R pod:pod /home/pod/stacks/portainer
(cd /home/pod/stacks/portainer && docker-compose up -d)
"#,
        },
        LinuxItem {
            id: "uptime-kuma",
            name: "Uptime Kuma",
            category: "3. Docker Stacks (~/stacks/)",
            kind: LinuxItemKind::DockerStack,
            desktop_default: false,
            server_default: true,
            port_hint: ":3001",
            desc: "Self-hosted service uptime dashboard and alerting monitor (very light on ARM64).",
            apt_pkgs: &[],
            install_script: r#"
mkdir -p /home/pod/stacks/uptime-kuma
cat > /home/pod/stacks/uptime-kuma/docker-compose.yml <<'YAML'
services:
  uptime-kuma:
    image: louislam/uptime-kuma:1
    container_name: uptime-kuma
    restart: unless-stopped
    ports:
      - "3001:3001"
    volumes:
      - ./data:/app/data
YAML
chown -R pod:pod /home/pod/stacks/uptime-kuma
(cd /home/pod/stacks/uptime-kuma && docker-compose up -d)
"#,
        },
        LinuxItem {
            id: "home-assistant",
            name: "Home Assistant Container",
            category: "3. Docker Stacks (~/stacks/)",
            kind: LinuxItemKind::DockerStack,
            desktop_default: false,
            server_default: false,
            port_hint: ":8123",
            desc: "Open-source smart home hub running in host-network mode (ideal on PoE+ Ethernet).",
            apt_pkgs: &[],
            install_script: r#"
mkdir -p /home/pod/stacks/home-assistant/config
cat > /home/pod/stacks/home-assistant/docker-compose.yml <<'YAML'
services:
  homeassistant:
    image: ghcr.io/home-assistant/home-assistant:stable
    container_name: homeassistant
    restart: unless-stopped
    network_mode: host
    volumes:
      - ./config:/config
      - /etc/localtime:/etc/localtime:ro
YAML
chown -R pod:pod /home/pod/stacks/home-assistant
(cd /home/pod/stacks/home-assistant && docker-compose up -d)
"#,
        },
        LinuxItem {
            id: "jellyfin",
            name: "Jellyfin Media Server",
            category: "3. Docker Stacks (~/stacks/)",
            kind: LinuxItemKind::DockerStack,
            desktop_default: false,
            server_default: false,
            port_hint: ":8096",
            desc: "Self-hosted media server with /dev/dri and Venus 4K /dev/video0+/dev/video1 passthrough.",
            apt_pkgs: &[],
            install_script: r#"
mkdir -p /home/pod/stacks/jellyfin/{config,cache,media}
cat > /home/pod/stacks/jellyfin/docker-compose.yml <<'YAML'
services:
  jellyfin:
    image: jellyfin/jellyfin:latest
    container_name: jellyfin
    restart: unless-stopped
    ports:
      - "8096:8096"
    devices:
      - /dev/dri:/dev/dri
      - /dev/video0:/dev/video0
      - /dev/video1:/dev/video1
    volumes:
      - ./config:/config
      - ./cache:/cache
      - ./media:/media
YAML
chown -R pod:pod /home/pod/stacks/jellyfin
(cd /home/pod/stacks/jellyfin && docker-compose up -d)
"#,
        },
        LinuxItem {
            id: "homepage",
            name: "Homepage Dashboard",
            category: "3. Docker Stacks (~/stacks/)",
            kind: LinuxItemKind::DockerStack,
            desktop_default: false,
            server_default: true,
            port_hint: ":3000",
            desc: "Clean, fast self-hosted homelab start page with Docker container widgets.",
            apt_pkgs: &[],
            install_script: r#"
mkdir -p /home/pod/stacks/homepage/config
cat > /home/pod/stacks/homepage/docker-compose.yml <<'YAML'
services:
  homepage:
    image: ghcr.io/gethomepage/homepage:latest
    container_name: homepage
    restart: unless-stopped
    ports:
      - "3000:3000"
    volumes:
      - ./config:/app/config
      - /var/run/docker.sock:/var/run/docker.sock:ro
YAML
chown -R pod:pod /home/pod/stacks/homepage
(cd /home/pod/stacks/homepage && docker-compose up -d)
"#,
        },
        LinuxItem {
            id: "filebrowser",
            name: "FileBrowser Web UI",
            category: "3. Docker Stacks (~/stacks/)",
            kind: LinuxItemKind::DockerStack,
            desktop_default: false,
            server_default: false,
            port_hint: ":8082",
            desc: "Lightweight web-based file manager for uploading and browsing files on the Pod.",
            apt_pkgs: &[],
            install_script: r#"
mkdir -p /home/pod/stacks/filebrowser
cat > /home/pod/stacks/filebrowser/docker-compose.yml <<'YAML'
services:
  filebrowser:
    image: filebrowser/filebrowser:latest
    container_name: filebrowser
    restart: unless-stopped
    ports:
      - "8082:80"
    volumes:
      - /home/pod:/srv
      - ./database.db:/database.db
YAML
touch /home/pod/stacks/filebrowser/database.db
chown -R pod:pod /home/pod/stacks/filebrowser
(cd /home/pod/stacks/filebrowser && docker-compose up -d)
"#,
        },
        LinuxItem {
            id: "watchtower",
            name: "Watchtower",
            category: "3. Docker Stacks (~/stacks/)",
            kind: LinuxItemKind::DockerStack,
            desktop_default: false,
            server_default: false,
            port_hint: "Background",
            desc: "Automatically pulls updated container images and restarts stacks on a schedule.",
            apt_pkgs: &[],
            install_script: r#"
mkdir -p /home/pod/stacks/watchtower
cat > /home/pod/stacks/watchtower/docker-compose.yml <<'YAML'
services:
  watchtower:
    image: containrrr/watchtower:latest
    container_name: watchtower
    restart: unless-stopped
    environment:
      - WATCHTOWER_CLEANUP=true
      - WATCHTOWER_POLL_INTERVAL=86400
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
YAML
chown -R pod:pod /home/pod/stacks/watchtower
(cd /home/pod/stacks/watchtower && docker-compose up -d)
"#,
        },
    ]
}

/// Build a single idempotent root bash script that installs all selected APT packages,
/// shell installers, and Docker Compose stacks.
pub fn build_linux_provision_script(selected_ids: &[String]) -> String {
    let all = linux_catalog();
    let chosen: Vec<&LinuxItem> = all
        .iter()
        .filter(|i| selected_ids.iter().any(|s| s == i.id))
        .collect();

    let mut apt_pkgs: Vec<&str> = Vec::new();
    let needs_docker = chosen
        .iter()
        .any(|i| i.kind == LinuxItemKind::DockerStack || i.id == "docker-engine");
    if needs_docker {
        for p in ["ca-certificates", "curl", "gnupg"] {
            apt_pkgs.push(p);
        }
    }
    for item in &chosen {
        for p in item.apt_pkgs {
            if !apt_pkgs.contains(p) {
                apt_pkgs.push(p);
            }
        }
    }

    let mut out = String::from("#!/bin/bash\nset -e\nexport DEBIAN_FRONTEND=noninteractive\n");
    if !apt_pkgs.is_empty() {
        out.push_str("echo '=== Updating APT and installing packages ==='\n");
        out.push_str("apt-get update -y\n");
        out.push_str(&format!("apt-get install -y {}\n", apt_pkgs.join(" ")));
    }
    if needs_docker {
        out.push_str(
            r#"echo '=== Installing official Docker CE + Compose v2 ==='
if ! dpkg -s docker-ce >/dev/null 2>&1; then
    install -m 0755 -d /etc/apt/keyrings
    curl -fsSL https://download.docker.com/linux/debian/gpg | gpg --dearmor --yes -o /etc/apt/keyrings/docker.gpg
    chmod a+r /etc/apt/keyrings/docker.gpg
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.gpg] https://download.docker.com/linux/debian bookworm stable" > /etc/apt/sources.list.d/docker.list
    apt-get update -y
    apt-get remove -y docker.io docker-compose containerd runc || true
    apt-get install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
fi
update-alternatives --set iptables /usr/sbin/iptables-legacy || true
update-alternatives --set ip6tables /usr/sbin/ip6tables-legacy || true
usermod -aG docker pod || true
systemctl reset-failed containerd docker || true
systemctl enable --now containerd docker || true
"#,
        );
    }
    for item in &chosen {
        if !item.install_script.trim().is_empty() {
            out.push_str(&format!("\necho '=== Configuring {} ==='\n", item.name));
            out.push_str(&item.install_script.trim().replace("docker-compose ", "docker compose "));
            out.push('\n');
        }
    }
    out.push_str("\nsync\necho '=== SP8096_LINUX_PROVISION_OK ==='\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_contains_unique_ids() {
        let items = linux_catalog();
        assert_eq!(items.len(), 20);
        let mut ids = HashSet::new();
        for item in &items {
            assert!(ids.insert(item.id), "duplicate linux_catalog id: {}", item.id);
        }
        assert!(ids.contains("portainer"));
        assert!(ids.contains("tailscale"));
    }

    #[test]
    fn docker_provision_script_includes_expected_sections() {
        let script = build_linux_provision_script(&["portainer".into(), "tailscale".into()]);
        assert!(script.starts_with("#!/bin/bash\n"));
        assert!(script.contains("=== Installing official Docker CE + Compose v2 ==="));
        assert!(script.contains("=== Configuring Portainer CE ==="));
        assert!(script.contains("=== Configuring Tailscale VPN ==="));
        assert!(script.contains("docker compose up -d"));
        assert!(script.trim_end().ends_with("echo '=== SP8096_LINUX_PROVISION_OK ==='"));
    }
}
