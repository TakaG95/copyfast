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

**CopyFast** è uno strumento gratuito per Windows x64 per **copiare e spostare grandi quantità di dati in modo veloce e sicuro**, con interfaccia grafica semplice e modalità a riga di comando. È un'alternativa leggera a TeraCopy: un solo eseguibile, niente installer, niente dipendenze.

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
- **Design**: tema "Moderno" (Stitch) con accent arancio `#F46A12` e superfici `#0E131E` / `#171C27` / `#1B202B`; l'impostazione precedente seguiva i principi "unslop" di Damir Sokolovsky (heydamir, CC BY 4.0).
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
- L'impostazione grafica precedente seguiva i principi "unslop" di Damir Sokolovsky (heydamir, CC BY 4.0).
- Font: di sistema (Segoe UI, Segoe UI Semibold, Consolas), nessun font ridistribuito.
- Icona e logo: disegnati per CopyFast, generati con `scripts/make_logo.py`; banner con `scripts/make_banner.py`.
