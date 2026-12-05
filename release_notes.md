# SupBoost for Linux v1.5.4 — Account transfer to the phone

> **EN** · [TR](#türkçe) · [RU](#русский)

## English

v1.5.4 brings the Linux port in line with Windows 1.5.4: the desktop can now
hand accounts over to the Android app.

### Highlights

- **`accounts.transfer`:** new PC Connection method returning each account's
  Steam session token, Steam Guard secrets, profile fields and game list.
  **Passwords are never exported.**
- **QR-only accounts keep working:** the phone logs in with the session token,
  so accounts added to the PC by QR code need no password. Use **PC → Accounts
  → Import from PC** on the phone and confirm.
- **Safe by design:** `full` remote scope required, explicit confirmation on the
  phone, and every transfer is written to the audit log.
- **Linux parity:** thanks to `ring` (rustls) and the same remote-host code as
  Windows, the whole PC Connection stack — pairing, TLS pinning, settings,
  accounts, logs and actions — is available on Linux.
- **`.deb` packaging:** `packaging/build-deb.sh` produces
  `dist/supbooster_1.5.4_amd64.deb` plus a `.sha256`; CI builds, tests, packages
  a tarball and a `.deb` and publishes them for `v*` tags.

### Install

```bash
sudo apt install ./supbooster_1.5.4_amd64.deb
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

v1.5.4, Linux sürümünü Windows 1.5.4 ile eşitler: masaüstü artık hesapları
Android uygulamasına devredebilir.

### Öne çıkanlar

- **`accounts.transfer`:** her hesabın Steam oturum anahtarını, Steam Guard
  secret'larını, profil alanlarını ve oyun listesini döndüren yeni PC Bağlantısı
  metodu. **Şifreler asla dışa aktarılmaz.**
- **QR ile eklenen hesaplar çalışır:** telefon oturum anahtarıyla giriş yapar,
  PC'ye QR ile eklenmiş hesaplarda şifre gerekmez. Telefonda **PC → Hesaplar →
  PC'den içe aktar** ile onaylayın.
- **Tasarım gereği güvenli:** `full` uzaktan izni gerekir, telefon açıkça onay
  ister ve her aktarım denetim kaydına yazılır.
- **Linux eşitliği:** `ring` (rustls) ve Windows ile aynı remote-host kodu
  sayesinde eşleştirme, TLS pinleme, ayarlar, hesaplar, loglar ve aksiyonlar
  Linux'ta da mevcut.
- **`.deb` paketleme:** `packaging/build-deb.sh`
  `dist/supbooster_1.5.4_amd64.deb` ve `.sha256` üretir; CI derleyip test ediyor,
  tarball ve `.deb` paketleyip `v*` etiketlerinde yayınlıyor.

### Kurulum

```bash
sudo apt install ./supbooster_1.5.4_amd64.deb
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

v1.5.4 приводит Linux-версию в соответствие с Windows 1.5.4: компьютер теперь
может передавать аккаунты в приложение Android.

### Главное

- **`accounts.transfer`:** новый метод «Подключения к ПК», возвращающий ключ
  сессии Steam, секреты Steam Guard, данные профиля и список игр каждого
  аккаунта. **Пароли никогда не экспортируются.**
- **Аккаунты из QR работают:** телефон входит по ключу сессии, поэтому
  аккаунтам, добавленным на ПК по QR-коду, пароль не нужен. На телефоне:
  **ПК → Аккаунты → Импортировать с ПК**, затем подтвердите.
- **Безопасно по замыслу:** требуется область `full`, телефон явно спрашивает
  подтверждение, каждый перенос попадает в журнал аудита.
- **Паритет с Linux:** благодаря `ring` (rustls) и тому же коду remote-host,
  что и в Windows, сопряжение, закрепление TLS, настройки, аккаунты, логи и
  действия доступны и в Linux.
- **Пакет `.deb`:** `packaging/build-deb.sh` создаёт
  `dist/supbooster_1.5.4_amd64.deb` и `.sha256`; CI собирает, тестирует,
  упаковывает tarball и `.deb` и публикует их для тегов `v*`.

### Установка

```bash
sudo apt install ./supbooster_1.5.4_amd64.deb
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
