<p align="center">
  <img src="docs/banner.png" alt="CopyFast — copia e sposta file veloce e sicuro per Windows x64" width="100%">
</p>

<p align="center">
  <a href="https://github.com/TakaG95/copyfast/releases/latest"><img src="https://img.shields.io/badge/Scarica-v1.0.2-F46A12?style=for-the-badge&logo=windows&logoColor=white" alt="Scarica v1.0.2"></a>
  <a href="#compilare"><img src="https://img.shields.io/badge/Compila-cargo%20build-F46A12?style=for-the-badge&logo=rust&logoColor=white" alt="Compila con Cargo"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-x64-0078D6?logo=windows&logoColor=white" alt="Windows x64">
  <img src="https://img.shields.io/badge/Rust-stable-orange?logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/GUI-egui%20%2F%20eframe-FFB693" alt="egui / eframe">
  <img src="https://img.shields.io/badge/portable-un%20solo%20exe-2EA043" alt="Portable: un solo exe">
  <img src="https://img.shields.io/badge/versione-1.0.2-F46A12" alt="Versione 1.0.2">
  <img src="https://img.shields.io/badge/licenza-uso%20personale%20libero-8A94A6" alt="Licenza: uso personale libero">
</p>

**CopyFast** è uno strumento gratuito per Windows x64 per **copiare e spostare grandi quantità di dati in modo veloce e sicuro**, con interfaccia grafica semplice e modalità a riga di comando. È leggero: un solo eseguibile, niente installer, niente dipendenze.

Autore: **TakaDev** · Licenza: uso personale libero

---

## Anteprima

| Panoramica | Scambio sorgente ↔ destinazione |
|:---:|:---:|
| [![Panoramica della GUI](docs/screenshots/01-panoramica.png)](docs/screenshots/01-panoramica.png) | [![Scambio con animazione e messaggio di conferma](docs/screenshots/02-scambio.png)](docs/screenshots/02-scambio.png) |
| **Trasferimento in corso** | **Completato** |
| [![Trasferimento in corso con velocità, grafico e barra](docs/screenshots/03-trasferimento.png)](docs/screenshots/03-trasferimento.png) | [![Riepilogo finale e coda con verifica superata](docs/screenshots/04-completato.png)](docs/screenshots/04-completato.png) |

Clicca su una schermata per aprirla a dimensione piena.

---

## Scarica

- **Ultima versione (GitHub Releases):** [CopyFast v1.0.2 — `copyfast.exe`](https://github.com/TakaG95/copyfast/releases/latest) + `SHA256SUMS.txt`
- **Nel repository:** [`dist/copyfast.exe`](dist/copyfast.exe) (circa 10,9 MB, portable, firmato self-signed)
- **SHA-256 di `dist/copyfast.exe` (v1.0.2):** `b77600d5764bb20cbb7c945137357f13341bad7e4b457266b70521ac394f1db2`

**Novità v1.0.2:** risolta la finestra bianca che compariva su alcuni PC Windows (per esempio portatili con GPU Intel + NVIDIA e display virtuale Parsec): la GUI ora usa Direct3D tramite **wgpu** invece di OpenGL (glow).

Doppio clic su `copyfast.exe` senza argomenti: si apre la finestra. La firma è **self-signed** (certificato locale, non di una CA pubblica): SmartScreen può mostrare un avviso. Dettagli e certificato pubblico in [Firma del binario](#firma-del-binario-self-signed).

---

## Caratteristiche

- **Portable**: un unico file `copyfast.exe` (circa 10 MB). Funziona da qualsiasi cartella, chiavetta USB o disco esterno. Non richiede .NET, Visual C++ Redistributable o altri runtime: usa solo DLL di sistema di Windows.
- **Veloce con dati enormi**:
  - copia parallela con più thread (default: min(CPU, 4), regolabile 1–16);
  - buffer grandi per thread (default 8 MB, regolabile 1–64 MB);
  - lettura sequenziale con suggerimento di cache a Windows (`FILE_FLAG_SEQUENTIAL_SCAN`);
  - su dischi esterni USB/SATA/SSD la copia procede a blocchi grandi con pochi spostamenti di testina.
- **Verifica di integrità opzionale**: nessuna, **xxHash3** (molto veloce) o **BLAKE3** (veloce e crittograficamente sicuro). Durante la copia si calcola l'hash della sorgente; poi il file copiato viene riletto dal disco e confrontato. Se non coincide, il file viene ricopiato (fino a 3 tentativi) e, se fallisce ancora, segnalato come errore.
- **Spostamento sicuro**: copia → (verifica) → solo se tutto è riuscito cancella la sorgente. Se qualcosa fallisce, la sorgente resta intatta. Alla fine rimuove le cartelle sorgente vuote.
- **Ripresa e gestione errori**:
  - copia in un file temporaneo `nome.copyfast.part` nella destinazione, rinominato a copia completata;
  - se annulli o se qualcosa va storto, rilanciando lo stesso trasferimento riparte **dal punto esatto** in cui era rimasto (dentro il file parziale) e salta i file già copiati e identici (stessa dimensione e data);
  - un file bloccato o non leggibile non ferma gli altri: viene ritentato e, se necessario, elencato nel riepilogo finale.
- **Cartelle, file singoli, più sorgenti**: copia ricorsiva, conserva la data di modifica, crea anche le cartelle vuote, salta collegamenti simbolici, supporta percorsi lunghi oltre 260 caratteri.
- **Preset di velocità**: combinazioni pronte di thread e buffer (Risparmio risorse, Bilanciato, Veloce, Massima velocità) da scegliere con un clic nella GUI o con `--preset` nella CLI; i valori restano modificabili a mano (diventa "Personalizzato").
- **Consigli sulle velocità in base al tuo PC**: all'avvio CopyFast legge thread logici e core fisici, RAM totale e tipo di disco di sorgente e destinazione (NVMe, SSD, HDD, USB/rimovibile); ogni preset mostra quanto costa su quel PC (thread usati e RAM occupata), il preset più adatto è evidenziato con il badge "Consigliato per il tuo PC" e una motivazione, e un avviso spiega che con una destinazione lenta o esterna il limite è il disco, non la CPU. Se l'hardware non è leggibile, i consigli restano generici e non compaiono errori.
- **GUI** (egui/eframe) con tema "Moderno" (palette scura, accento arancio): colonna preset velocità, schede Sorgente e Destinazione con etichette sopra le schede e pulsante "Scambia" (icona + testo, tooltip "Scambia sorgente e destinazione", rotazione breve al clic), coda di trasferimenti, scheda del trasferimento attivo con velocità in grande e grafico degli ultimi 30 secondi, dettaglio per thread, pausa/riprendi, annulla, riepilogo finale con errori. Animazioni solo lato GUI (barra di avanzamento interpolata, hover/pressione dei pulsanti, comparsa e uscita di righe della coda e messaggi di stato, evidenziazione del trascinamento): il motore di copia non viene mai rallentato. Puoi anche trascinare file e cartelle nella finestra.
- **Logo**: generato da `scripts/make_logo.py` (piastrella scura, foglio bianco, freccia arancio) negli asset `assets/logo_256.png/.rgba`, `assets/logo_mark.png`, `assets/logo.ico` e `assets/icon.o`. Il banner del README è generato da `scripts/make_banner.py` in `docs/banner.png`. I font della GUI sono di sistema (Segoe UI, Segoe UI Semibold, Consolas): nessun font ridistribuito.
- **Design**: tema "Moderno" (Stitch) con accent arancio `#F46A12` e superfici `#0E131E` / `#171C27` / `#1B202B`.
- **CLI** con gli stessi motori: `copy`, `move`, `hash`, `verify`.

---

## Renderer grafico (dalla v1.0.2)

Dalla versione **1.0.2** la GUI usa **Direct3D tramite wgpu** (backend di eframe) invece di OpenGL/glow. Su alcuni PC Windows (per esempio portatili con GPU Intel + NVIDIA e display virtuale Parsec) il backend OpenGL creava un contesto valido senza errori, ma la finestra restava bianca; con wgpu la finestra si disegna correttamente. Richiede Windows 10/11 con driver grafici aggiornati.

![CopyFast v1.0.2 con renderer wgpu](docs/screenshots/copyfast-wgpu.png)

---

## Compilare

Requisiti: [Rust](https://rustup.rs) (toolchain `stable`). Il progetto usa il target **`x86_64-pc-windows-gnu`** (indicato in `rust-toolchain.toml`): è autosufficiente e non richiede Visual Studio né la Windows SDK. Se manca, rustup lo scarica al primo comando.

```powershell
cd copyfast
cargo build --release
```

L'eseguibile esce in `target\x86_64-pc-windows-gnu\release\copyfast.exe`.
La build è già ottimizzata: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`, CRT statico.

Per compilare, copiare in `dist\` e firmare in un colpo solo:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build.ps1
```

Per firmare soltanto (dopo aver copiato l'exe in `dist\`):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sign.ps1
```

Per rigenerare logo e banner (richiede Python 3 con Pillow):

```powershell
python scripts\make_logo.py
python scripts\make_banner.py
```

---

## Come si usa

### GUI (uso normale)

**Doppio clic su `copyfast.exe`** senza argomenti: si apre la finestra (la console lampeggiante si chiude da sola).

1. Aggiungi una o più **Sorgenti** (pulsante `+ Aggiungi` / `File...` / `Cartella...`, campo di testo con Invio, oppure trascina i file nella finestra). Le sorgenti aggiunte compaiono subito in un elenco dentro la scheda Sorgente, con icona, nome, contatore arancione e pulsante per rimuoverle. Il pulsante "Scambia" scambia sorgente e destinazione quando c'è una sola sorgente (o quando i percorsi sono ancora nei campi di testo); con più sorgenti chiede di ridurle a una.
2. Scegli la **Destinazione** con `Sfoglia...`.
3. Scegli **Copia** o **Sposta**, la **verifica** (default BLAKE3) e il **preset di velocità** (default Bilanciato). Se vuoi, modifica a mano thread e buffer: il preset diventa "Personalizzato".
4. Premi **Aggiungi alla coda**. Il trasferimento parte subito; puoi aggiungerne altri mentre uno è in corso.
5. Nella coda vedi per ogni lavoro: dimensioni, barra di avanzamento, velocità, tempo rimanente, stato, pulsanti **Pausa/Riprendi** e **Annulla**. In basso: dettaglio dei file in copia per ogni thread e il riepilogo dell'ultimo lavoro.
6. Se annulli un lavoro, rilancialo con gli stessi percorsi (opzione "Riprendi" attiva) per continuare da dove era rimasto.

### Riga di comando (CLI)

```
copyfast copy <sorgenti...> <destinazione> [opzioni]
copyfast move <sorgenti...> <destinazione> [opzioni]
copyfast hash <file> [--algo xxh3|blake3]
copyfast verify <sorgente> <destinazione> [--algo xxh3|blake3] [--threads N]
copyfast gui
```

Opzioni di `copy` / `move`:

| Opzione | Significato |
|---|---|
| `--preset risparmio\|bilanciato\|veloce\|massimo` | Preset di velocità (default `bilanciato`) |
| `--threads N` | Thread di copia (sovrascrive il preset; default min(CPU, 4)) |
| `--buffer-mb N` | Buffer per thread in MB (sovrascrive il preset; default 8) |
| `--verify none\|xxh3\|blake3` | Verifica di integrità (default `none`) |
| `--no-resume` | Sovrascrive sempre; non riprende i file parziali |
| `--quiet` | Meno output |

Preset di velocità:

| Preset | Thread | Buffer per thread | Ideale per |
|---|---|---|---|
| Risparmio risorse (`risparmio`) | 1 | 1 MB | uso in background, PC lenti, pochi consumi |
| Bilanciato (`bilanciato`) | fino a 4 (min(CPU, 4)) | 8 MB | uso quotidiano (default) |
| Veloce (`veloce`) | fino a 8 (min(CPU, 8), almeno 2) | 16 MB | SSD, molti file |
| Massima velocità (`massimo`) | fino a 16 (min(CPU, 16), almeno 4) | 32 MB | NVMe, file grandi |

Con `--threads` o `--buffer-mb` espliciti il preset viene sovrascritto ("personalizzato").

Esempi:

```powershell
copyfast copy D:\Foto E:\Backup --verify blake3
copyfast move C:\Video D:\Archivio --verify xxh3 --threads 4 --buffer-mb 16
copyfast copy D:\Foto E:\Backup --preset veloce --verify xxh3
copyfast copy D:\Foto E:\Backup --preset risparmio
copyfast hash D:\Backup\film.mkv --algo blake3
copyfast verify D:\Foto E:\Backup\Foto --algo blake3
```

Codici di uscita: `0` completato, `1` completato con errori, `2` file diversi (comando `verify`), `3` annullato (rilanciare per riprendere), `4` argomenti errati.

Con `Ctrl+C` durante copia/spostamento: il primo colpo annulla in modo pulito (i file parziali restano per la ripresa), il secondo termina subito.

Note sulla semantica dei percorsi:
- sorgente **cartella** `D:\Foto` → destinazione `E:\Backup` crea `E:\Backup\Foto\...`;
- sorgente **file** `D:\foto.jpg` → destinazione `E:\Backup` crea `E:\Backup\foto.jpg`;
- la destinazione deve essere una cartella (viene creata se non esiste).

---

## Firma del binario (self-signed)

L'eseguibile in `dist\copyfast.exe` è **firmato con Authenticode (SHA-256)** usando un certificato **self-signed** creato su questo PC:

- Soggetto: `CN=TakaDev CopyFast (self-signed)`
- Tipo: code signing (EKU `1.3.6.1.5.5.7.3.3`), chiave RSA 3072, SHA-256, validità 3 anni
- Posizione: store dell'utente corrente `Cert:\CurrentUser\My` (chiave privata non esportabile, resta solo su questo PC)
- Certificato pubblico: `cert\copyfast-selfsigned.cer` (serve solo per installarlo come attendibile su altri PC)
- Firma applicata con `Set-AuthenticodeSignature` (PowerShell), perché in questo PC `signtool.exe` della Windows SDK non è installato.

Script utili:

| Script | Cosa fa |
|---|---|
| `scripts\make-cert.ps1` | Crea il certificato (se manca) e esporta `cert\copyfast-selfsigned.cer` |
| `scripts\sign.ps1` | Firma `dist\copyfast.exe` con il certificato nello store |
| `scripts\build.ps1` | Compila in release, copia in `dist\` e firma |
| `scripts\trust-cert.ps1` | Installa il certificato pubblico come attendibile (utente corrente, senza admin) |

### Limiti della firma self-signed (importante)

- La firma è **valida solo localmente**: non è emessa da un'Autorità di Certificazione riconosciuta da Windows. Per questo `Get-AuthenticodeSignature` mostra stato `UnknownError` ("catena termina in un certificato radice non attendibile") finché il certificato non viene installato tra quelli attendibili.
- **SmartScreen e "Editore sconosciuto"**: un certificato self-signed **non** dà reputazione SmartScreen. Su questo PC, dopo aver installato il certificato come attendibile, l'avviso "Editore sconosciuto" nelle proprietà del file sparisce e la firma risulta valida; l'avviso SmartScreen al download da Internet può comunque restare, perché SmartScreen si basa su reputazione e certificati EV/OV riconosciuti.
- Su un **altro PC** la firma risulta non attendibile finché non si importa `cert\copyfast-selfsigned.cer` tra i certificati attendibili (vedi sotto). La chiave privata non è nel progetto: per firmare su un altro PC va creato lì un nuovo certificato con `scripts\make-cert.ps1`.
- Chiunque abbia accesso a questo PC con il tuo utente potrebbe usare la chiave nello store per firmare altri file: è normale per un certificato utente self-signed.
- Per una firma riconosciuta ovunque senza avvisi serve un certificato **OV o EV** (a pagamento) emesso da una CA pubblica, con chiave in un token/HSM; in alternativa un servizio di firma cloud. Non è necessario per l'uso personale.

### Come rendere il certificato attendibile (togliere l'avviso su questo PC)

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\trust-cert.ps1
```

oppure a mano, senza admin (utente corrente):

```powershell
certutil -user -addstore Root cert\copyfast-selfsigned.cer
certutil -user -addstore TrustedPublisher cert\copyfast-selfsigned.cer
```

Dopo l'installazione, `Get-AuthenticodeSignature dist\copyfast.exe` deve mostrare `Status: Valid`. Per rimuoverlo: apri `certmgr.msc` → "Autorità di certificazione radice attendibili" → Certificati → elimina `TakaDev CopyFast (self-signed)`, e ripeti in "Editori attendibili".

Per verificare la firma:

```powershell
Get-AuthenticodeSignature .\dist\copyfast.exe | Format-List Status, StatusMessage, SignerCertificate
```

---

## Struttura del progetto

```
copyfast/
├─ Cargo.toml              dipendenze e profilo release ottimizzato
├─ rust-toolchain.toml     toolchain stable-x86_64-pc-windows-gnu
├─ .cargo/config.toml      target GNU + CRT statico
├─ .gitignore              esclude target/ e i file temporanei
├─ src/
│  ├─ lib.rs               libreria di CopyFast (moduli del binario)
│  ├─ main.rs              avvio CopyFast: senza argomenti GUI, con argomenti CLI
│  ├─ engine.rs            motore: scansione, copia parallela, hash, verifica, ripresa, move sicuro
│  ├─ hw.rs                rilevamento hardware (core, RAM, tipo di disco) e consigli sui preset
│  ├─ gui.rs               interfaccia grafica egui/eframe (renderer wgpu/Direct3D)
│  ├─ ui_kit.rs            tema e componenti UI della GUI
│  ├─ cli.rs               riga di comando (clap)
│  └─ util.rs              formattazione byte/velocità/tempi
├─ assets/                 logo (PNG/ICO/RGBA) e icona Windows (icon.o)
├─ docs/
│  ├─ banner.png           banner del README (scripts/make_banner.py)
│  └─ screenshots/         schermate reali della GUI CopyFast
├─ scripts/                build, certificato, firma, trust, logo e banner
├─ cert/copyfast-selfsigned.cer   certificato pubblico (nessuna chiave privata)
├─ dist/copyfast.exe       eseguibile compilato e firmato (portable) + SHA256SUMS.txt
└─ README.md
```

File generati durante il lavoro (temporanei, si possono cancellare):
- `*.copyfast.part` nella destinazione, solo finché un trasferimento è incompleto o annullato.

## Note e limiti noti

- Non copia collegamenti simbolici o giunzioni (li salta).
- I permessi NTFS/ACL non vengono replicati (su USB con FAT/exFAT non esistono); vengono conservate data di modifica e contenuto.
- La verifica BLAKE3/xxHash3 richiede la rilettura del file copiato, quindi un trasferimento con verifica è più lento di uno senza (indicativamente circa metà della velocità, a seconda del disco).
- Con file molto piccoli e tantissimi file, il limite è il disco (operazioni al secondo), non la CPU.
- La GUI richiede Direct3D (wgpu): Windows 10/11 con driver grafici aggiornati.
- Testato su dischi USB dall'autore.

---

## Licenza e crediti

- **CopyFast** è distribuito con licenza **d'uso personale libero**: puoi usarlo gratis per uso personale. Il codice è pubblico su questo repository.
- Autore: **TakaDev**.

---

# English version

**CopyFast** is a free tool for Windows x64 to **copy and move large amounts of data quickly and safely**, with a simple graphical interface and a command-line mode. It is lightweight: one single executable, no installer, no dependencies.

Author: **TakaDev** · License: free personal use

---

## Preview

| Overview | Source ↔ destination swap |
|:---:|:---:|
| [![GUI overview](docs/screenshots/01-panoramica.png)](docs/screenshots/01-panoramica.png) | [![Swap with animation and confirmation message](docs/screenshots/02-scambio.png)](docs/screenshots/02-scambio.png) |
| **Transfer in progress** | **Completed** |
| [![Transfer in progress with speed, graph and progress bar](docs/screenshots/03-trasferimento.png)](docs/screenshots/03-trasferimento.png) | [![Final summary and queue with verification passed](docs/screenshots/04-completato.png)](docs/screenshots/04-completato.png) |

Click a screenshot to open it at full size.

---

## Download

- **Latest version (GitHub Releases):** [CopyFast v1.0.2 — `copyfast.exe`](https://github.com/TakaG95/copyfast/releases/latest) + `SHA256SUMS.txt`
- **In the repository:** [`dist/copyfast.exe`](dist/copyfast.exe) (about 10.9 MB, portable, self-signed)
- **SHA-256 of `dist/copyfast.exe` (v1.0.2):** `b77600d5764bb20cbb7c945137357f13341bad7e4b457266b70521ac394f1db2`

**What is new in v1.0.2:** fixed the white window that appeared on some Windows PCs (for example laptops with Intel + NVIDIA GPUs and a Parsec virtual display): the GUI now uses Direct3D through **wgpu** instead of OpenGL (glow).

Double-click `copyfast.exe` with no arguments to open the window. The signature is **self-signed** (a local certificate, not from a public CA): SmartScreen may show a warning. Details and public certificate in [Binary signature (self-signed)](#binary-signature-self-signed).

---

## Features

- **Portable**: one single `copyfast.exe` file (about 10 MB). It runs from any folder, USB drive or external disk. It does not need .NET, the Visual C++ Redistributable or other runtimes: it uses only Windows system DLLs.
- **Fast with huge amounts of data**:
  - parallel copy with multiple threads (default: min(CPU, 4), adjustable 1–16);
  - large buffers per thread (default 8 MB, adjustable 1–64 MB);
  - sequential reads with a Windows cache hint (`FILE_FLAG_SEQUENTIAL_SCAN`);
  - on external USB/SATA/SSD disks the copy uses large blocks with few head movements.
- **Optional integrity check**: none, **xxHash3** (very fast) or **BLAKE3** (fast and cryptographically secure). During the copy the source hash is computed; then the copied file is read back from disk and compared. If it does not match, the file is copied again (up to 3 attempts) and, if it still fails, reported as an error.
- **Safe move**: copy → (verify) → delete the source only if everything succeeded. If something fails, the source stays intact. At the end it removes empty source folders.
- **Resume and error handling**:
  - copies to a temporary file `name.copyfast.part` in the destination, renamed when the copy is complete;
  - if you cancel or something goes wrong, running the same transfer again resumes **from the exact point** where it stopped (inside the partial file) and skips files that are already copied and identical (same size and date);
  - a locked or unreadable file does not stop the others: it is retried and, if needed, listed in the final summary.
- **Folders, single files, multiple sources**: recursive copy, keeps the modification date, creates empty folders too, skips symbolic links, supports long paths over 260 characters.
- **Speed presets**: ready-made combinations of threads and buffer (Resource saving, Balanced, Fast, Maximum speed) to pick with one click in the GUI or with `--preset` in the CLI; the values stay editable by hand (it becomes "Custom").
- **Speed advice based on your PC**: at startup CopyFast reads logical threads and physical cores, total RAM and the disk type of source and destination (NVMe, SSD, HDD, USB/removable); each preset shows its cost on that PC (threads used and RAM taken), the best preset is highlighted with the badge "Recommended for your PC" and a reason, and a note explains that with a slow or external destination the limit is the disk, not the CPU. If the hardware cannot be read, the advice stays generic and no errors appear.
- **GUI** (egui/eframe) with the "Modern" theme (dark palette, orange accent): speed preset column, Source and Destination tabs with labels above the tabs and a "Swap" button (icon + text, tooltip "Swap source and destination", short rotation on click), transfer queue, active transfer tab with large speed and a graph of the last 30 seconds, per-thread detail, pause/resume, cancel, final summary with errors. Animations only in the GUI (interpolated progress bar, button hover/press, queue rows and status messages appearing and leaving, drag highlight): the copy engine is never slowed down. You can also drag files and folders into the window.
- **Logo**: generated by `scripts/make_logo.py` (dark tile, white sheet, orange arrow) into the assets `assets/logo_256.png/.rgba`, `assets/logo_mark.png`, `assets/logo.ico` and `assets/icon.o`. The README banner is generated by `scripts/make_banner.py` into `docs/banner.png`. The GUI fonts are system fonts (Segoe UI, Segoe UI Semibold, Consolas): no font is redistributed.
- **Design**: "Modern" theme (Stitch) with orange accent `#F46A12` and surfaces `#0E131E` / `#171C27` / `#1B202B`.
- **CLI** with the same engines: `copy`, `move`, `hash`, `verify`.

---

## Graphics renderer (since v1.0.2)

Since version **1.0.2** the GUI uses **Direct3D through wgpu** (an eframe backend) instead of OpenGL/glow. On some Windows PCs (for example laptops with Intel + NVIDIA GPUs and a Parsec virtual display) the OpenGL backend created a valid context without errors, but the window stayed white; with wgpu the window draws correctly. It requires Windows 10/11 with up-to-date graphics drivers.

![CopyFast v1.0.2 with the wgpu renderer](docs/screenshots/copyfast-wgpu.png)

---

## Build

Requirements: [Rust](https://rustup.rs) (toolchain `stable`). The project uses the **`x86_64-pc-windows-gnu`** target (set in `rust-toolchain.toml`): it is self-contained and does not need Visual Studio or the Windows SDK. If it is missing, rustup downloads it on the first command.

```powershell
cd copyfast
cargo build --release
```

The executable is written to `target\x86_64-pc-windows-gnu\release\copyfast.exe`.
The build is already optimized: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`, static CRT.

To build, copy to `dist\` and sign in one step:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build.ps1
```

To sign only (after copying the exe to `dist\`):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sign.ps1
```

To regenerate logo and banner (needs Python 3 with Pillow):

```powershell
python scripts\make_logo.py
python scripts\make_banner.py
```

---

## Usage

### GUI (normal use)

**Double-click `copyfast.exe`** with no arguments to open the window (the flashing console closes by itself).

1. Add one or more **Sources** (`+ Add` button / `File...` / `Folder...`, text field with Enter, or drag files into the window). Added sources appear at once in a list inside the Source tab, with icon, name, orange counter and a button to remove them. The "Swap" button swaps source and destination when there is one source (or when the paths are still in the text fields); with more sources it asks you to reduce them to one.
2. Choose the **Destination** with `Browse...`.
3. Choose **Copy** or **Move**, the **verification** (default BLAKE3) and the **speed preset** (default Balanced). If you want, change threads and buffer by hand: the preset becomes "Custom".
4. Press **Add to queue**. The transfer starts at once; you can add more while one is running.
5. In the queue you see for each job: size, progress bar, speed, time left, state, **Pause/Resume** and **Cancel** buttons. At the bottom: detail of the files being copied per thread and the summary of the last job.
6. If you cancel a job, run it again with the same paths ("Resume" option on) to continue where it stopped.

### Command line (CLI)

```
copyfast copy <sources...> <destination> [options]
copyfast move <sources...> <destination> [options]
copyfast hash <file> [--algo xxh3|blake3]
copyfast verify <source> <destination> [--algo xxh3|blake3] [--threads N]
copyfast gui
```

Options for `copy` / `move`:

| Option | Meaning |
|---|---|
| `--preset risparmio\|bilanciato\|veloce\|massimo` | Speed preset (default `bilanciato`) |
| `--threads N` | Copy threads (overrides the preset; default min(CPU, 4)) |
| `--buffer-mb N` | Buffer per thread in MB (overrides the preset; default 8) |
| `--verify none\|xxh3\|blake3` | Integrity check (default `none`) |
| `--no-resume` | Always overwrite; does not resume partial files |
| `--quiet` | Less output |

Speed presets:

| Preset | Threads | Buffer per thread | Ideal for |
|---|---|---|---|
| Resource saving (`risparmio`) | 1 | 1 MB | background use, slow PCs, low usage |
| Balanced (`bilanciato`) | up to 4 (min(CPU, 4)) | 8 MB | everyday use (default) |
| Fast (`veloce`) | up to 8 (min(CPU, 8), at least 2) | 16 MB | SSD, many files |
| Maximum speed (`massimo`) | up to 16 (min(CPU, 16), at least 4) | 32 MB | NVMe, large files |

With explicit `--threads` or `--buffer-mb` the preset is overridden ("custom").

Examples:

```powershell
copyfast copy D:\Photos E:\Backup --verify blake3
copyfast move C:\Video D:\Archive --verify xxh3 --threads 4 --buffer-mb 16
copyfast copy D:\Photos E:\Backup --preset veloce --verify xxh3
copyfast copy D:\Photos E:\Backup --preset risparmio
copyfast hash D:\Backup\film.mkv --algo blake3
copyfast verify D:\Photos E:\Backup\Photos --algo blake3
```

Exit codes: `0` completed, `1` completed with errors, `2` files differ (`verify` command), `3` cancelled (run again to resume), `4` wrong arguments.

With `Ctrl+C` during copy/move: the first press cancels cleanly (partial files stay for resume), the second one exits at once.

Path semantics notes:
- **folder** source `D:\Photos` → destination `E:\Backup` creates `E:\Backup\Photos\...`;
- **file** source `D:\photo.jpg` → destination `E:\Backup` creates `E:\Backup\photo.jpg`;
- the destination must be a folder (it is created if it does not exist).

---

## Binary signature (self-signed)

The executable in `dist\copyfast.exe` is **signed with Authenticode (SHA-256)** using a **self-signed** certificate created on this PC:

- Subject: `CN=TakaDev CopyFast (self-signed)`
- Type: code signing (EKU `1.3.6.1.5.5.7.3.3`), RSA 3072 key, SHA-256, valid for 3 years
- Location: current user store `Cert:\CurrentUser\My` (private key not exportable, stays only on this PC)
- Public certificate: `cert\copyfast-selfsigned.cer` (only needed to install it as trusted on other PCs)
- Signature applied with `Set-AuthenticodeSignature` (PowerShell), because on this PC `signtool.exe` from the Windows SDK is not installed.

Useful scripts:

| Script | What it does |
|---|---|
| `scripts\make-cert.ps1` | Creates the certificate (if missing) and exports `cert\copyfast-selfsigned.cer` |
| `scripts\sign.ps1` | Signs `dist\copyfast.exe` with the certificate in the store |
| `scripts\build.ps1` | Builds in release, copies to `dist\` and signs |
| `scripts\trust-cert.ps1` | Installs the public certificate as trusted (current user, no admin) |

### Limits of the self-signed signature (important)

- The signature is **valid only locally**: it is not issued by a Certification Authority that Windows trusts. That is why `Get-AuthenticodeSignature` shows `UnknownError` ("chain ends in an untrusted root certificate") until the certificate is installed as trusted.
- **SmartScreen and "Unknown publisher"**: a self-signed certificate **does not** give SmartScreen reputation. On this PC, after installing the certificate as trusted, the "Unknown publisher" warning in the file properties disappears and the signature is valid; the SmartScreen warning when downloading from the Internet can still remain, because SmartScreen is based on reputation and recognized EV/OV certificates.
- On **another PC** the signature is not trusted until you import `cert\copyfast-selfsigned.cer` as trusted (see below). The private key is not in the project: to sign on another PC, create a new certificate there with `scripts\make-cert.ps1`.
- Anyone with access to this PC as your user could use the key in the store to sign other files: this is normal for a self-signed user certificate.
- For a signature recognized everywhere with no warnings you need a paid **OV or EV** certificate from a public CA, with the key in a token/HSM; or a cloud signing service. It is not needed for personal use.

### How to trust the certificate (remove the warning on this PC)

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\trust-cert.ps1
```

or by hand, no admin (current user):

```powershell
certutil -user -addstore Root cert\copyfast-selfsigned.cer
certutil -user -addstore TrustedPublisher cert\copyfast-selfsigned.cer
```

After installation, `Get-AuthenticodeSignature dist\copyfast.exe` must show `Status: Valid`. To remove it: open `certmgr.msc` → "Trusted Root Certification Authorities" → Certificates → delete `TakaDev CopyFast (self-signed)`, then repeat in "Trusted Publishers".

To check the signature:

```powershell
Get-AuthenticodeSignature .\dist\copyfast.exe | Format-List Status, StatusMessage, SignerCertificate
```

---

## Project structure

```
copyfast/
├─ Cargo.toml              dependencies and optimized release profile
├─ rust-toolchain.toml     toolchain stable-x86_64-pc-windows-gnu
├─ .cargo/config.toml      GNU target + static CRT
├─ .gitignore              excludes target/ and temporary files
├─ src/
│  ├─ lib.rs               CopyFast library (binary modules)
│  ├─ main.rs              CopyFast startup: no arguments = GUI, with arguments = CLI
│  ├─ engine.rs            engine: scan, parallel copy, hash, verify, resume, safe move
│  ├─ hw.rs                hardware detection (cores, RAM, disk type) and preset advice
│  ├─ gui.rs               egui/eframe graphical interface (wgpu/Direct3D renderer)
│  ├─ ui_kit.rs            GUI theme and UI components
│  ├─ cli.rs               command line (clap)
│  └─ util.rs              byte/speed/time formatting
├─ assets/                 logo (PNG/ICO/RGBA) and Windows icon (icon.o)
├─ docs/
│  ├─ banner.png           README banner (scripts/make_banner.py)
│  └─ screenshots/         real CopyFast GUI screenshots
├─ scripts/                build, certificate, sign, trust, logo and banner
├─ cert/copyfast-selfsigned.cer   public certificate (no private key)
├─ dist/copyfast.exe       compiled and signed executable (portable) + SHA256SUMS.txt
└─ README.md
```

Files generated during work (temporary, can be deleted):
- `*.copyfast.part` in the destination, only while a transfer is incomplete or cancelled.

## Notes and known limits

- Does not copy symbolic links or junctions (it skips them).
- NTFS permissions/ACLs are not replicated (they do not exist on FAT/exFAT USB drives); modification date and content are kept.
- BLAKE3/xxHash3 verification requires reading the copied file again, so a transfer with verification is slower than one without (roughly about half the speed, depending on the disk).
- With very small files and a very high file count, the limit is the disk (operations per second), not the CPU.
- The GUI requires Direct3D (wgpu): Windows 10/11 with up-to-date graphics drivers.
- Tested on USB disks by the author.

---

## License and credits

- **CopyFast** is released under the **free personal use** license: you can use it for free for personal use. The code is public on this repository.
- Author: **TakaDev**.
