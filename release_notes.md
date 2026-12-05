# SupBoost for Linux v1.5.3 — Mobile Connection + PC Connection

> **EN** · [TR](#türkçe) · [RU](#русский)

## English

v1.5.3 brings the Linux port in line with Windows.

### Highlights

- **`MOBILE` tab:** connect to the SupBoost Android app, pin its certificate
  and mirror its status, 90 settings fields, accounts, logs and account import.
  Works over Wi-Fi, USB tethering, ADB forward and Tailscale.
- **PC Connection server:** an optional TLS server so the Android app can
  control this PC. Enable it in **Settings → PC Connection**; off by default,
  TCP 8765 by default, with six-digit pairing, countdown/rotation, device trust
  and revoke, TLS fingerprint and LAN addresses.
- **Same secure transport:** 4-byte big-endian length + UTF-8 JSON over
  TLS 1.2+ with SHA-256 certificate pinning (rustls, ring).
- **Conflict-safe settings** (`settings_rev`), masked secrets, write-only
  passwords, EN/TR/RU schema labels.
- **`.deb` packaging:** `packaging/build-deb.sh` produces
  `dist/supbooster_1.5.3_amd64.deb` plus a `.sha256`. CI now builds, tests,
  packages a tarball and a `.deb`, and publishes them for `v*` tags.

### Install

```bash
sudo apt install ./supbooster_1.5.3_amd64.deb
# or the portable tarball
tar -xzf supbooster-linux-x86_64.tar.gz
```

### Firewall

If the phone cannot connect over Wi-Fi, allow inbound TCP 8765:

```bash
sudo ufw allow 8765/tcp
# or
sudo firewall-cmd --add-port=8765/tcp
```

---

## Türkçe

v1.5.3, Linux sürümünü Windows ile eşitler.

### Öne çıkanlar

- **`MOBİL` sekmesi:** SupBoost Android uygulamasına bağlanın, sertifikasını
  pinleyin; durum, 90 ayar alanı, hesaplar, loglar ve hesap içe aktarmayı
  yansıtın. Wi-Fi, USB tethering, ADB forward ve Tailscale ile çalışır.
- **PC Bağlantısı sunucusu:** Android uygulamasının bu PC'yi yönetmesi için
  isteğe bağlı TLS sunucusu. **Ayarlar → PC Bağlantısı** bölümünden açılır;
  varsayılan kapalı, varsayılan TCP 8765, altı haneli eşleştirme, geri sayım/
  yenileme, cihaz güveni ve kaldırma, TLS parmak izi ve LAN adresleri.
- **Aynı güvenli taşıma:** TLS 1.2+ üzerinden 4 bayt big-endian uzunluk +
  UTF-8 JSON ve SHA-256 sertifika pinleme (rustls, ring).
- **Çakışmasız ayarlar** (`settings_rev`), maskelenen gizli alanlar, yalnızca
  yazılabilir şifreler, EN/TR/RU şema etiketleri.
- **`.deb` paketleme:** `packaging/build-deb.sh`
  `dist/supbooster_1.5.3_amd64.deb` ve `.sha256` üretir. CI artık derleyip
  test ediyor, tarball ve `.deb` paketleyip `v*` etiketlerinde yayınlıyor.

### Kurulum

```bash
sudo apt install ./supbooster_1.5.3_amd64.deb
# veya taşınabilir tarball
tar -xzf supbooster-linux-x86_64.tar.gz
```

### Güvenlik duvarı

Telefon Wi-Fi üzerinden bağlanamıyorsa gelen TCP 8765'e izin verin:

```bash
sudo ufw allow 8765/tcp
# veya
sudo firewall-cmd --add-port=8765/tcp
```

---

## Русский

v1.5.3 приводит Linux-версию в соответствие с Windows.

### Главное

- **Вкладка `MOBILE`:** подключение к приложению SupBoost Android, закрепление
  его сертификата и зеркалирование состояния, 90 полей настроек, аккаунтов,
  логов и импорта аккаунтов. Работает по Wi-Fi, USB-тетерингу, ADB forward и
  Tailscale.
- **Сервер «Подключение к ПК»:** необязательный TLS-сервер, чтобы приложение
  Android управляло этим ПК. Включается в **Настройки → Подключение к ПК**;
  по умолчанию выключен, TCP 8765, шестизначное сопряжение, обратный отсчёт и
  обновление кода, доверие и отзыв устройств, отпечаток TLS и адреса LAN.
- **Тот же защищённый транспорт:** 4-байтная длина big-endian + UTF-8 JSON
  поверх TLS 1.2+ с закреплением SHA-256 сертификата (rustls, ring).
- **Настройки без конфликтов** (`settings_rev`), маскированные секреты,
  пароли только для записи, подписи схемы EN/TR/RU.
- **Пакет `.deb`:** `packaging/build-deb.sh` создаёт
  `dist/supbooster_1.5.3_amd64.deb` и `.sha256`. CI собирает, тестирует,
  упаковывает tarball и `.deb` и публикует их для тегов `v*`.

### Установка

```bash
sudo apt install ./supbooster_1.5.3_amd64.deb
# или переносимый tarball
tar -xzf supbooster-linux-x86_64.tar.gz
```

### Брандмауэр

Если телефон не подключается по Wi-Fi, разрешите входящий TCP 8765:

```bash
sudo ufw allow 8765/tcp
# или
sudo firewall-cmd --add-port=8765/tcp
```
