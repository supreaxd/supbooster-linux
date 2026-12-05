# SupBoost (Linux)

[SupBoost / SteamHourBooster](https://github.com/supreaxd/SteamHourBooster)
projesinin yerel Linux portu. Arayüz egui/eframe olarak kalır; Windows'a özgü
katman freedesktop/Linux karşılıklarıyla değiştirilmiştir.

Windows sürümü orijinal projede geliştirilmeye devam eder; bu depo onu etkilemez.

## Özellikler

- Çoklu hesap Steam boost, hesap bazlı zamanlama, oyun rotasyonu, dinamik durum
  başlığı, otomatik yeniden bağlanma ve Steam Guard girişi.
- Envanter tarayıcı, My Listings, kart düşüşleri, akıllı otomatik satış, takas
  kuralları ve canlı Steam Market fiyatlarıyla otomatik yeniden fiyatlandırma.
- Hesap sağlığı, canlı loglar (CSV/TXT dışa aktarma), yapılandırma
  yedekleme/içe aktarma/dışa aktarma ve CSV çıktıları.
- StatusNotifierItem sistem tepsisi, tepsie küçültme, her zaman üstte, kompakt
  mod ve özel başlık çubuğu.
- `powerprofilesctl` ile gece düşük performans modu.
- Boost sırasında `systemd-inhibit` ile uyku engelleme.
- `notify-send` ile masaüstü bildirimleri.
- XDG otomatik başlatma (`~/.config/autostart/supbooster.desktop`).
- ChaCha20-Poly1305 ile şifrelenmiş kimlik bilgileri. Anahtar
  `~/.config/SupBoost/secret.key` dosyasında `0600` izinleriyle tutulur.
- **Mobil Bağlantı (v1.5.3):** SupBoost Android uygulamasına bağlanıp onu
  masaüstünden yönetin. Altı haneli kodla bir kez eşleştirin; bağlantı TLS 1.2+
  ve SHA-256 sertifika pinleme ile korunur.
- **PC Bağlantısı (v1.5.3):** Android uygulamasının bu PC'yi yönetmesi için
  isteğe bağlı TLS sunucusu (durum, hesaplar, ayarlar, loglar ve aksiyonlar).
  Varsayılan olarak kapalıdır; **Ayarlar -> PC Bağlantısı** bölümünden açılır.

## Gereksinimler

- Linux x86_64, X11 veya Wayland.
- Rust stable ve Cargo (<https://rustup.rs>).
- Derleme bağımlılıkları:

  **Debian / Ubuntu**
  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev \
    libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev
  ```

  **Fedora**
  ```bash
  sudo dnf install gcc gcc-c++ make pkgconf-pkg-config \
    libxkbcommon-devel libxkbcommon-x11 wayland-devel libX11-devel \
    libXcursor-devel libXrandr-devel libXi-devel mesa-libGL-devel
  ```

  **Arch Linux**
  ```bash
  sudo pacman -S base-devel pkgconf libxkbcommon libxkbcommon-x11 wayland \
    libx11 libxcursor libxrandr libxi mesa
  ```

- İsteğe bağlı araçlar: `zenity`/`kdialog`, `notify-send`,
  `powerprofilesctl`, `systemd-inhibit`.

## Derleme ve çalıştırma

```bash
cargo build --release
./target/release/supbooster
```

Geliştirme için:

```bash
cargo run
cargo test
```

## Kurulum

```bash
./packaging/install.sh
```

Betik `target/release/supbooster` yoksa otomatik derler ve programı kullanıcı
dizinine kurar:

| Öğe | Yol |
| --- | --- |
| Çalıştırılabilir dosya | `~/.local/bin/supbooster` |
| Masaüstü girdisi | `~/.local/share/applications/supbooster.desktop` |
| Simge | `~/.local/share/icons/hicolor/256x256/apps/supbooster.png` |

`~/.local/bin` dizininin `PATH` içinde olduğundan emin olun.

Taşınabilir arşiv:

```bash
./packaging/build-release.sh
# -> supbooster-linux-x86_64.tar.gz + .sha256
```

### Debian / Ubuntu paketi (.deb)

```bash
./packaging/build-deb.sh
# -> dist/supbooster_1.5.3_amd64.deb
sudo apt install ./dist/supbooster_1.5.3_amd64.deb
```

Her GitHub sürümü kaynak arşivini, taşınabilir arşivi ve `.deb` paketini içerir.

Kaldırma:

```bash
./packaging/install.sh --uninstall
```

## Sistem tepsisi

Tepsi, D-Bus üzerinden StatusNotifierItem (`ksni`) kullanır. KDE Plasma'da
doğrudan çalışır. GNOME için *AppIndicator and KStatusNotifierItem Support*
eklentisini kurun. SNI desteği yoksa uygulama pencereyi görev çubuğunda tutar;
“tepsiye küçült” normal küçültmeye döner.

## Veri konumları

| Veri | Yol |
| --- | --- |
| Ayar | `${XDG_CONFIG_HOME:-~/.config}/SupBoost/booster_config.json` |
| Anahtar | `${XDG_CONFIG_HOME:-~/.config}/SupBoost/secret.key` (`0600`) |
| Loglar | `${XDG_DATA_HOME:-~/.local/share}/SupBoost/logs/` |
| Önbellekler | `${XDG_DATA_HOME:-~/.local/share}/SupBoost/` |
| Otomatik başlatma | `${XDG_CONFIG_HOME:-~/.config}/autostart/supbooster.desktop` |

Windows yapılandırması ve DPAPI ile şifrelenmiş kimlik bilgileri Linux'ta
kullanılamaz; hesapları yeniden ekleyin.

## Windows → Linux karşılıkları

| Windows | Linux |
| --- | --- |
| DPAPI | ChaCha20-Poly1305 + `0600` anahtar dosyası |
| Registry / Görev Zamanlayıcı | XDG autostart girdisi |
| `powercfg` gece planı | `powerprofilesctl set power-saver` + geri yükleme |
| `SetThreadExecutionState` | `systemd-inhibit --mode=block sleep infinity` |
| `Shell_NotifyIcon` | `ksni` StatusNotifierItem |
| `IFileDialog` | `zenity` / `kdialog` |
| MessageBox | `notify-send` |
| DWM / HyperGlass | düz renkli tema yüzeyi |
| `.exe` güncelleyici | devre dışı; `packaging/install.sh` veya paket yöneticisi |

## Notlar

- HyperGlass kompozitör bulanıklığı Windows'a özgüdür; Linux'ta renk/ton
  ayarları korunur, yüzey düz renkli çizilir.
- Uygulama içi güncelleme devre dışıdır.
- Wayland, uygulama odakta değilken global kısayol vermez.
- Steam otomasyonu Steam Abonelik Sözleşmesi'ni ihlal edebilir; sorumluluk
  kullanıcıya aittir. Valve Corporation ile bağlantılı değildir.

## Lisans

MIT. Ayrıntılar için [LICENSE](LICENSE).
