<a id="italiano"></a>

<p align="center">
  <img src="docs/banner.png" alt="CopyFast — copia e sposta file veloce e sicuro per Windows x64" width="100%">
</p>

<p align="center">
  <a href="https://github.com/TakaG95/copyfast/releases/latest"><img src="https://img.shields.io/badge/Scarica-v1.0.5-F46A12?style=for-the-badge&logo=windows&logoColor=white" alt="Scarica v1.0.5"></a>
  <a href="#per-sviluppatori-e-utenti-avanzati"><img src="https://img.shields.io/badge/Compila-cargo%20build-F46A12?style=for-the-badge&logo=rust&logoColor=white" alt="Compila con Cargo"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-x64-0078D6?logo=windows&logoColor=white" alt="Windows x64">
  <img src="https://img.shields.io/badge/Rust-stable-orange?logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/GUI-egui%20%2F%20eframe-FFB693" alt="egui / eframe">
  <img src="https://img.shields.io/badge/portable-un%20solo%20exe-2EA043" alt="Portable: un solo exe">
  <img src="https://img.shields.io/badge/versione-1.0.5-F46A12" alt="Versione 1.0.5">
  <img src="https://img.shields.io/badge/licenza-uso%20personale%20libero-8A94A6" alt="Licenza: uso personale libero">
</p>

**CopyFast** è un programma gratuito per Windows x64 per **copiare e spostare tanti file in modo veloce e sicuro**, con una finestra semplice e anche una modalità a riga di comando. È leggero: un solo file eseguibile, nessuna installazione, nessuna dipendenza.

Autore: **TakaDev** · Licenza: uso personale libero

Italiano · [English version](#english-version)

---

## Anteprima

| Panoramica | Scambio sorgente ↔ destinazione |
|:---:|:---:|
| [![Panoramica della GUI](docs/screenshots/01-panoramica.png)](docs/screenshots/01-panoramica.png) | [![Scambio con animazione e messaggio di conferma](docs/screenshots/02-scambio.png)](docs/screenshots/02-scambio.png) |
| **Trasferimento in corso** | **Completato** |
| [![Trasferimento in corso con velocità, grafico, barra e indicazione Stand-by bloccato](docs/screenshots/03-trasferimento.png)](docs/screenshots/03-trasferimento.png) | [![Riepilogo finale e coda con verifica superata](docs/screenshots/04-completato.png)](docs/screenshots/04-completato.png) |
| **In pausa: stand-by ancora bloccato** | **Annullato: blocco rilasciato** |
| [![Copia in pausa con l'indicazione Stand-by bloccato](docs/screenshots/05-standby-pausa.png)](docs/screenshots/05-standby-pausa.png) | [![Copia annullata senza blocco stand-by](docs/screenshots/06-annullato.png)](docs/screenshots/06-annullato.png) |
| **Verifica in corso** | **Verifica superata** |
| [![Verifica in corso, attendere... con avanzamento e percentuale](docs/screenshots/07-verifica.png)](docs/screenshots/07-verifica.png) | [![Riepilogo finale con Verifica superata](docs/screenshots/04-completato.png)](docs/screenshots/04-completato.png) |

Clicca su una schermata per aprirla a dimensione piena.

---

## Scarica

- **Ultima versione:** [CopyFast v1.0.5 — `copyfast.exe`](https://github.com/TakaG95/copyfast/releases/latest) + `SHA256SUMS.txt`
- **Nel repository:** [`dist/copyfast.exe`](dist/copyfast.exe) (circa 10,9 MB, portable)
- **SHA-256 di `dist/copyfast.exe` (v1.0.5):** `2f5ec503a36333838005fc89a080ec07f7afcb191b6be8ca21525f744eeb1b33`

Doppio clic su `copyfast.exe` senza argomenti: si apre la finestra. Non serve installare nulla: funziona da qualsiasi cartella, chiavetta USB o disco esterno.

La firma del file è **self-signed** (un certificato locale, non di un'autorità pubblica): Windows SmartScreen può mostrare un avviso al primo avvio. Dettagli nella sezione [Per sviluppatori e utenti avanzati](#per-sviluppatori-e-utenti-avanzati).

### Novità della v1.0.5 (28/12/2026)

- **Percorsi lunghi oltre 260 caratteri**: il prefisso `\\?\` (o `\\?\UNC\`) viene applicato in modo centralizzato a sorgenti e destinazioni dopo la normalizzazione (percorsi relativi, `/` → `\`, spazi e punti finali), e vale per scansione, rinomina, cancellazione, verifica, ripresa, file `.copyfast.part`, cartelle create e percorsi PC → PC. Autotest con percorso oltre 300 caratteri in copia, rinomina finale e verifica.
- **Verifica in corso**: durante la verifica la finestra mostra «Verifica in corso, attendere...» con indicatore animato, barra, percentuale e byte/file verificati; a fine verifica diventa «Verifica superata».
- **Tempo rimanente più stabile**: media mobile sugli ultimi 3 secondi aggiornata ogni 500 ms, arrotondamento leggibile (`45 s`, `2 min 5 s`, `1 h 02 min`), «In pausa» o «Calcolo...» quando la velocità è ferma o troppo bassa, e nessun tempo di copia durante la verifica.

---

## Caratteristiche

- **Portable**: un unico file `copyfast.exe` (circa 10 MB). Non servono .NET, Visual C++ Redistributable o altri runtime: usa solo DLL di sistema di Windows.
- **Veloce con tanti dati**: copia in parallelo con più thread, buffer grandi per thread, lettura sequenziale e blocchi grandi sui dischi esterni USB/SATA/SSD.
- **Verifica di integrità**: si può scegliere se non verificare, usare **xxHash3** (molto veloce) o **BLAKE3** (veloce e sicuro). Il file copiato viene riletto e confrontato; se non coincide viene ricopiato (fino a 3 tentativi) e, se fallisce ancora, segnalato come errore.
- **Spostamento sicuro**: copia, verifica e solo se tutto è riuscito cancella la sorgente. Se qualcosa va storto, la sorgente resta intatta. Alla fine rimuove le cartelle sorgente vuote.
- **Ripresa**: se annulli un trasferimento o qualcosa va storto, rilanciando lo stesso trasferimento riparte dal punto esatto in cui era rimasto e salta i file già copiati e identici.
- **Errori senza blocchi**: un file bloccato o non leggibile non ferma gli altri; viene ritentato e, se serve, elencato nel riepilogo finale.
- **Cartelle, file singoli, più sorgenti**: copia ricorsiva, conserva la data di modifica, crea anche le cartelle vuote, salta i collegamenti simbolici.
- **Percorsi lunghi oltre 260 caratteri**: prefisso `\\?\`/`\\?\UNC\` applicato a sorgente e destinazione in scansione, copia, rinomina finale, cancellazione, verifica, ripresa, `.copyfast.part`, cartelle create e PC → PC; i percorsi vengono normalizzati prima (relativi, `/` → `\`, spazi finali).
- **Verifica in corso chiara**: durante la rilettura compare «Verifica in corso, attendere...» con indicatore animato, barra, percentuale e byte/file verificati; a fine verifica diventa «Verifica superata».
- **Tempo rimanente stabile**: media mobile sugli ultimi 3 secondi (aggiornata ogni 500 ms), formato leggibile e arrotondato; «In pausa» o «Calcolo...» se la velocità crolla o è troppo bassa; in verifica il tempo di copia non viene mostrato.
- **Preset di velocità**: combinazioni pronte di thread e buffer (Risparmio risorse, Bilanciato, Veloce, Massima velocità) da scegliere con un clic; i valori restano modificabili a mano.
- **Consigli per il tuo PC**: all'avvio CopyFast legge processore, RAM e tipo di disco di sorgente e destinazione, e indica il preset più adatto con un badge "Consigliato per il tuo PC".
- **Finestra semplice**: tema scuro "Moderno" con accento arancio, coda di trasferimenti, velocità in grande, grafico degli ultimi 30 secondi, dettaglio per thread, pausa/riprendi, annulla, riepilogo finale con errori. Puoi anche trascinare file e cartelle nella finestra.
- **Stand-by bloccato durante le copie**: mentre un trasferimento è in corso, anche in pausa, CopyFast impedisce al PC di andare in sospensione e allo schermo di spegnersi (`SetThreadExecutionState`). Il blocco vale anche con la finestra in secondo piano e viene rilasciato a fine copia, in caso di annullamento o errore. La finestra mostra l'indicazione **Stand-by bloccato** nella barra in alto e nella coda.
- **Finalizzazione robusta**: se antivirus, Explorer o un altro programma tengono occupato il file di destinazione o il temporaneo, CopyFast ritenta la rinomina con brevi attese e, se il file finale è già identico e verificato, non segnala errori. Se la sorgente cambia durante la copia o la verifica fallisce, il messaggio indica il motivo preciso e il file temporaneo viene rimosso.
- **Riga di comando**: stessi motori della GUI, per chi preferisce lo script o il terminale.

---

## Come si usa

**Doppio clic su `copyfast.exe`**: si apre la finestra (la console lampeggiante si chiude da sola).

1. Aggiungi una o più **Sorgenti** con `+ Aggiungi` / `File...` / `Cartella...`, scrivendo il percorso e premendo Invio, oppure trascinando i file nella finestra.
2. Scegli la **Destinazione** con `Sfoglia...`.
3. Scegli **Copia** o **Sposta**, la **verifica** (default BLAKE3) e il **preset di velocità** (default Bilanciato).
4. Premi **Aggiungi alla coda**: il trasferimento parte subito. Puoi aggiungerne altri mentre uno è in corso.
5. Nella coda vedi dimensione, barra di avanzamento, velocità, tempo rimanente, stato e i pulsanti **Pausa/Riprendi** e **Annulla**. In basso trovi i file in copia per ogni thread e il riepilogo dell'ultimo lavoro.
6. Se annulli un lavoro, rilancialo con gli stessi percorsi per continuare da dove era rimasto.

Per l'uso da terminale vedi la sezione [Per sviluppatori e utenti avanzati](#per-sviluppatori-e-utenti-avanzati).

---

## Note e limiti noti

- Non copia collegamenti simbolici o giunzioni (li salta).
- I permessi NTFS/ACL non vengono replicati (su USB con FAT/exFAT non esistono); vengono conservate data di modifica e contenuto.
- La verifica BLAKE3/xxHash3 richiede la rilettura del file copiato, quindi un trasferimento con verifica è più lento di uno senza (indicativamente circa metà della velocità, a seconda del disco).
- Con file molto piccoli e tantissimi file, il limite è il disco (operazioni al secondo), non la CPU.
- La finestra richiede Direct3D (wgpu): Windows 10/11 con driver grafici aggiornati.
- Testato su dischi USB dall'autore.

---

## Licenza e crediti

- **CopyFast** è distribuito con licenza **d'uso personale libero**: puoi usarlo gratis per uso personale. Il codice è pubblico su questo repository.
- Autore: **TakaDev**.

---

## Per sviluppatori e utenti avanzati

<details>
<summary><b>Riga di comando (CLI)</b></summary>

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

Durante copia e spostamento (GUI e CLI) CopyFast blocca stand-by e spegnimento dello schermo; la CLI stampa lo stato del blocco all'avvio e il rilascio alla fine.

Note sulla semantica dei percorsi:
- sorgente **cartella** `D:\Foto` → destinazione `E:\Backup` crea `E:\Backup\Foto\...`;
- sorgente **file** `D:\foto.jpg` → destinazione `E:\Backup` crea `E:\Backup\foto.jpg`;
- la destinazione deve essere una cartella (viene creata se non esiste).

</details>

<details>
<summary><b>Firma del binario (self-signed)</b></summary>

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

### Limiti della firma self-signed

- La firma è **valida solo localmente**: non è emessa da un'Autorità di Certificazione riconosciuta da Windows. Per questo `Get-AuthenticodeSignature` mostra stato `UnknownError` ("catena termina in un certificato radice non attendibile") finché il certificato non viene installato tra quelli attendibili.
- **SmartScreen e "Editore sconosciuto"**: un certificato self-signed **non** dà reputazione SmartScreen. Su questo PC, dopo aver installato il certificato come attendibile, l'avviso "Editore sconosciuto" nelle proprietà del file sparisce e la firma risulta valida; l'avviso SmartScreen al download da Internet può comunque restare.
- Su un **altro PC** la firma risulta non attendibile finché non si importa `cert\copyfast-selfsigned.cer` tra i certificati attendibili. La chiave privata non è nel progetto: per firmare su un altro PC va creato lì un nuovo certificato con `scripts\make-cert.ps1`.
- Chiunque abbia accesso a questo PC con il tuo utente potrebbe usare la chiave nello store per firmare altri file: è normale per un certificato utente self-signed.
- Per una firma riconosciuta ovunque senza avvisi serve un certificato **OV o EV** (a pagamento) emesso da una CA pubblica. Non è necessario per l'uso personale.

### Come rendere il certificato attendibile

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

</details>

<details>
<summary><b>Compilare dal codice sorgente</b></summary>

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

</details>

<details>
<summary><b>Renderer grafico (dalla v1.0.2)</b></summary>

Dalla versione **1.0.2** la GUI usa **Direct3D tramite wgpu** (backend di eframe) invece di OpenGL/glow. Su alcuni PC Windows (per esempio portatili con GPU Intel + NVIDIA e display virtuale Parsec) il backend OpenGL creava un contesto valido senza errori, ma la finestra restava bianca; con wgpu la finestra si disegna correttamente. Richiede Windows 10/11 con driver grafici aggiornati.

![CopyFast v1.0.2 con renderer wgpu](docs/screenshots/copyfast-wgpu.png)

</details>

<details>
<summary><b>Struttura del progetto</b></summary>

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
│  ├─ power.rs             blocco stand-by/schermo durante le copie (SetThreadExecutionState)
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

</details>

---
---

# English version

**CopyFast** is a free program for Windows x64 to **copy and move many files quickly and safely**, with a simple window and also a command-line mode. It is lightweight: one single executable, no installation, no dependencies.

Author: **TakaDev** · License: free personal use

[Italiano](#italiano) · English

---

## Preview

| Overview | Source ↔ destination swap |
|:---:|:---:|
| [![GUI overview](docs/screenshots/01-panoramica.png)](docs/screenshots/01-panoramica.png) | [![Swap with animation and confirmation message](docs/screenshots/02-scambio.png)](docs/screenshots/02-scambio.png) |
| **Transfer in progress** | **Completed** |
| [![Transfer in progress with speed, graph, progress bar and Stand-by blocked indicator](docs/screenshots/03-trasferimento.png)](docs/screenshots/03-trasferimento.png) | [![Final summary and queue with verification passed](docs/screenshots/04-completato.png)](docs/screenshots/04-completato.png) |
| **Paused: stand-by still blocked** | **Cancelled: block released** |
| [![Paused copy with the Stand-by blocked indicator](docs/screenshots/05-standby-pausa.png)](docs/screenshots/05-standby-pausa.png) | [![Cancelled copy without the stand-by block](docs/screenshots/06-annullato.png)](docs/screenshots/06-annullato.png) |
| **Verification in progress** | **Verification passed** |
| [![Verification in progress, please wait... with progress and percentage](docs/screenshots/07-verifica.png)](docs/screenshots/07-verifica.png) | [![Final summary with Verification passed](docs/screenshots/04-completato.png)](docs/screenshots/04-completato.png) |

Click a screenshot to open it at full size.

---

## Download

- **Latest version:** [CopyFast v1.0.5 — `copyfast.exe`](https://github.com/TakaG95/copyfast/releases/latest) + `SHA256SUMS.txt`
- **In the repository:** [`dist/copyfast.exe`](dist/copyfast.exe) (about 10.9 MB, portable)
- **SHA-256 of `dist/copyfast.exe` (v1.0.5):** `2f5ec503a36333838005fc89a080ec07f7afcb191b6be8ca21525f744eeb1b33`

Double-click `copyfast.exe` with no arguments to open the window. You do not need to install anything: it runs from any folder, USB drive or external disk.

The file signature is **self-signed** (a local certificate, not from a public authority): Windows SmartScreen may show a warning at the first start. Details in the section [For developers and advanced users](#for-developers-and-advanced-users).

### What's new in v1.0.5 (28/12/2026)

- **Long paths over 260 characters**: the `\\?\` (or `\\?\UNC\`) prefix is applied centrally to sources and destinations after normalization (relative paths, `/` → `\`, trailing spaces and dots), and covers scan, rename, delete, verification, resume, `.copyfast.part` files, created folders and PC → PC paths. Autotest with a path over 300 characters for copy, final rename and verification.
- **Verification in progress**: during verification the window shows “Verification in progress, please wait...” with an animated indicator, bar, percentage and verified bytes/files; at the end it becomes “Verification passed”.
- **Steadier time remaining**: moving average over the last 3 seconds updated every 500 ms, readable rounding (`45 s`, `2 min 5 s`, `1 h 02 min`), “Paused” or “Calculating...” when speed stops or is too low, and no copy time during verification.

---

## Features

- **Portable**: one single `copyfast.exe` file (about 10 MB). It does not need .NET, the Visual C++ Redistributable or other runtimes: it uses only Windows system DLLs.
- **Fast with lots of data**: parallel copy with multiple threads, large buffers per thread, sequential reads and large blocks on external USB/SATA/SSD disks.
- **Integrity check**: you can choose no check, **xxHash3** (very fast) or **BLAKE3** (fast and secure). The copied file is read back and compared; if it does not match it is copied again (up to 3 attempts) and, if it still fails, reported as an error.
- **Safe move**: copy, verify and delete the source only if everything succeeded. If something goes wrong, the source stays intact. At the end it removes empty source folders.
- **Resume**: if you cancel a transfer or something goes wrong, running the same transfer again resumes from the exact point where it stopped and skips files that are already copied and identical.
- **Errors without blocks**: a locked or unreadable file does not stop the others; it is retried and, if needed, listed in the final summary.
- **Folders, single files, multiple sources**: recursive copy, keeps the modification date, creates empty folders too, skips symbolic links.
- **Long paths over 260 characters**: `\\?\`/`\\?\UNC\` prefix applied to source and destination in scan, copy, final rename, delete, verification, resume, `.copyfast.part`, created folders and PC → PC; paths are normalized first (relative, `/` → `\`, trailing spaces).
- **Clear verification in progress**: while reading back, the window shows “Verification in progress, please wait...” with an animated indicator, bar, percentage and verified bytes/files; at the end it becomes “Verification passed”.
- **Steady time remaining**: moving average over the last 3 seconds (updated every 500 ms), readable rounded format; “Paused” or “Calculating...” when speed drops or is too low; copy time is not shown during verification.
- **Speed presets**: ready-made combinations of threads and buffer (Resource saving, Balanced, Fast, Maximum speed) to pick with one click; the values stay editable by hand.
- **Advice for your PC**: at startup CopyFast reads the CPU, RAM and disk type of source and destination, and shows the best preset with a "Recommended for your PC" badge.
- **Simple window**: dark "Modern" theme with an orange accent, transfer queue, large speed value, graph of the last 30 seconds, per-thread detail, pause/resume, cancel, final summary with errors. You can also drag files and folders into the window.
- **Stand-by blocked during copies**: while a transfer is running, including while paused, CopyFast prevents the PC from sleeping and the display from turning off (`SetThreadExecutionState`). The block also applies when the window is in the background and is released when the copy ends, is cancelled or fails. The window shows the **Stand-by bloccato** indicator in the top bar and in the queue.
- **Robust finalization**: if antivirus, Explorer or another program keeps the destination file or the temporary file busy, CopyFast retries the rename with short waits and does not report an error if the final file is already identical and verified. If the source changes during the copy or verification fails, the message states the exact reason and the temporary file is removed.
- **Command line**: the same engines as the GUI, for scripts and terminals.

---

## Usage

**Double-click `copyfast.exe`**: the window opens (the flashing console closes by itself).

1. Add one or more **Sources** with `+ Add` / `File...` / `Folder...`, by typing the path and pressing Enter, or by dragging files into the window.
2. Choose the **Destination** with `Browse...`.
3. Choose **Copy** or **Move**, the **verification** (default BLAKE3) and the **speed preset** (default Balanced).
4. Press **Add to queue**: the transfer starts at once. You can add more while one is running.
5. In the queue you see size, progress bar, speed, time left, state and the **Pause/Resume** and **Cancel** buttons. At the bottom you find the files being copied per thread and the summary of the last job.
6. If you cancel a job, run it again with the same paths to continue where it stopped.

For terminal use, see the section [For developers and advanced users](#for-developers-and-advanced-users).

---

## Notes and known limits

- Does not copy symbolic links or junctions (it skips them).
- NTFS permissions/ACLs are not replicated (they do not exist on FAT/exFAT USB drives); modification date and content are kept.
- BLAKE3/xxHash3 verification requires reading the copied file again, so a transfer with verification is slower than one without (roughly about half the speed, depending on the disk).
- With very small files and a very high file count, the limit is the disk (operations per second), not the CPU.
- The window requires Direct3D (wgpu): Windows 10/11 with up-to-date graphics drivers.
- Tested on USB disks by the author.

---

## License and credits

- **CopyFast** is released under the **free personal use** license: you can use it for free for personal use. The code is public on this repository.
- Author: **TakaDev**.

---

## For developers and advanced users

<details>
<summary><b>Command line (CLI)</b></summary>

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

During copy and move (GUI and CLI) CopyFast blocks stand-by and display sleep; the CLI prints the block state at start and its release at the end.

Path semantics notes:
- **folder** source `D:\Photos` → destination `E:\Backup` creates `E:\Backup\Photos\...`;
- **file** source `D:\photo.jpg` → destination `E:\Backup` creates `E:\Backup\photo.jpg`;
- the destination must be a folder (it is created if it does not exist).

</details>

<details>
<summary><b>Binary signature (self-signed)</b></summary>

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

### Limits of the self-signed signature

- The signature is **valid only locally**: it is not issued by a Certification Authority that Windows trusts. That is why `Get-AuthenticodeSignature` shows `UnknownError` ("chain ends in an untrusted root certificate") until the certificate is installed as trusted.
- **SmartScreen and "Unknown publisher"**: a self-signed certificate **does not** give SmartScreen reputation. On this PC, after installing the certificate as trusted, the "Unknown publisher" warning in the file properties disappears and the signature is valid; the SmartScreen warning when downloading from the Internet can still remain.
- On **another PC** the signature is not trusted until you import `cert\copyfast-selfsigned.cer` as trusted. The private key is not in the project: to sign on another PC, create a new certificate there with `scripts\make-cert.ps1`.
- Anyone with access to this PC as your user could use the key in the store to sign other files: this is normal for a self-signed user certificate.
- For a signature recognized everywhere with no warnings you need a paid **OV or EV** certificate from a public CA. It is not needed for personal use.

### How to trust the certificate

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

</details>

<details>
<summary><b>Build from source</b></summary>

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

</details>

<details>
<summary><b>Graphics renderer (since v1.0.2)</b></summary>

Since version **1.0.2** the GUI uses **Direct3D through wgpu** (an eframe backend) instead of OpenGL/glow. On some Windows PCs (for example laptops with Intel + NVIDIA GPUs and a Parsec virtual display) the OpenGL backend created a valid context without errors, but the window stayed white; with wgpu the window draws correctly. It requires Windows 10/11 with up-to-date graphics drivers.

![CopyFast v1.0.2 with the wgpu renderer](docs/screenshots/copyfast-wgpu.png)

</details>

<details>
<summary><b>Project structure</b></summary>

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
│  ├─ power.rs             stand-by/display block during copies (SetThreadExecutionState)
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

</details>
