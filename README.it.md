# Dropall

**Un solo programma per scaricare tutto: video, musica, file e torrent.**

[English](README.md) · **Italiano**

<p align="center">
  <img src="docs/screenshots/it-home.png" alt="Dropall: l'elenco dei download con avanzamento, velocità e dettagli" width="860">
</p>

Dropall è un programma gratuito e semplice per scaricare ciò che ti serve da internet. Incolli un link, premi un pulsante e al resto pensa lui:

- **Video e musica** da YouTube e Spotify, nel formato e nella qualità che preferisci.
- **Qualsiasi file** da un indirizzo web, più veloce grazie a più connessioni insieme, con code che puoi pianificare.
- **Torrent**: incolla un link magnet, apri un file `.torrent` oppure clicca un link magnet nel browser.

> **Usalo con responsabilità.** Dropall è uno strumento neutro: non ospita né distribuisce nulla. Scarica e condividi solo contenuti che hai il diritto di scaricare: tuoi, di pubblico dominio, con una licenza che lo permette o con il permesso del titolare. Sei tu il responsabile di ciò che scarichi. Vedi le [Avvertenze legali](#avvertenze-legali).

Funziona su **Windows, Linux e macOS**, è piccolo e leggero (l'AppImage per Linux pesa circa 10 MB), parla **italiano o inglese** in base al tuo sistema e ti avvisa quando c'è una nuova versione, lasciando a te la scelta.

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/it-link.png" alt="La finestra Aggiungi download con il link di un video: video o solo audio, formato, qualità e cartella" width="100%"></td>
    <td width="50%"><img src="docs/screenshots/it-files.png" alt="La finestra Aggiungi download con tre link a file: cartella e quando iniziare" width="100%"></td>
  </tr>
  <tr>
    <td align="center"><sub>Aggiungere un video: solo le scelte che servono</sub></td>
    <td align="center"><sub>Aggiungere più file insieme</sub></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/it-settings.png" alt="Impostazioni di video e musica" width="100%"></td>
    <td><img src="docs/screenshots/it-torrent.png" alt="Impostazioni dei torrent" width="100%"></td>
  </tr>
  <tr>
    <td align="center"><sub>Impostazioni, una sezione alla volta</sub></td>
    <td align="center"><sub>Torrent: condivisione, limite di upload, lista di blocco</sub></td>
  </tr>
</table>

## Novità della 0.29

- **Interfaccia rifatta**: i pulsanti in alto, gli stati e i tipi di file a sinistra, una tabella al centro e in basso i dettagli del download scelto.
- **I file incompleti si riconoscono**: finiscono con `.dropall` e prendono il loro nome solo quando sono interi.
- **Video e musica si mettono in pausa e si riprendono**, anche dopo aver chiuso Dropall, e quelli non riusciti si riprovano con un clic.

La storia completa è nella pagina *Releases* e, dopo ogni aggiornamento, dentro il programma.

## Cosa fa

**Semplice da usare**

- **Incolla e scarica**: premi Ctrl+V in qualunque punto dell'elenco, oppure *Aggiungi*. Se hai appena copiato un link lo trovi già scritto. Dropall capisce da solo se è un video, un file o un torrent e mostra solo le opzioni che servono.
- **Un solo elenco per tutto**, diviso per stato, con dimensione, avanzamento, velocità e tempo che manca. Un clic su una colonna lo ordina; si può cercare e filtrare per stato o tipo di file.
- **Più download insieme** con Ctrl+clic, Maiusc+clic o Ctrl+A. Il doppio clic apre il file, il clic destro mostra gli altri comandi.
- **Un file a metà non sembra finito**: `film.mkv` si chiama `film.mkv.dropall` finché non è completo, torrent compresi. I video a metà stanno nella cartella `Incompleti.dropall`, che alla fine sparisce.
- **Tutto anche da tastiera**: F1 elenca le scorciatoie, Ctrl+K apre una barra dove scrivi cosa vuoi fare.

**Video e musica**

- Video in MP4, MKV o WebM, con la qualità massima che vuoi (fino a 4K).
- Audio in MP3, M4A (AAC), Opus, OGG Vorbis, FLAC o WAV, con scelta del bitrate.
- **Pausa, ripresa e nuovo tentativo**, anche dopo aver chiuso il programma.
- **Playlist intere**, ognuna nella sua cartella, o solo i video che scegli nell'*Anteprima*.
- **Iscrizioni**: segui un canale o una playlist e scarichi solo i video nuovi.
- Sottotitoli, capitoli, copertina e metadati dentro il file.
- Lo stesso volume per tutti i brani con [mp3rgain](https://github.com/M-Igashi/mp3rgain), senza ricodificare (MP3 e M4A).

**Qualsiasi file (download manager)**

- **Più connessioni per file** (da 1 a 16): il file viene diviso in blocchi scaricati in parallelo. Quanto si guadagna dipende dal server (vedi sotto).
- **Code e orari**: quante code vuoi, e ognuna può partire e fermarsi da sola agli orari e nei giorni che scegli, anche a cavallo della mezzanotte. Quando aggiungi dei file puoi anche scegliere *Subito*, *Stasera alle 22* o *Dopo gli altri*.
- **Limite di velocità** per tutti i download, a portata di clic nella barra in basso; può cambiare in una fascia oraria o valere per un solo download.
- **Tutti i file di una pagina web**: incolli l'indirizzo e scegli quali scaricare. Gli elenchi di link si possono importare ed esportare.
- Controlla prima lo spazio su disco, salta i link già presenti, riprova da solo se cade la rete e può verificare lo SHA-256 di un file.
- Pausa e ripresa funzionano anche dopo aver chiuso l'app, se il server lo permette.

**Torrent**

- Incolla **link magnet** o indirizzi `.torrent`, **apri un file `.torrent`** (dal menu, trascinandolo sulla finestra o con «Apri con»), oppure clicca un **link magnet nel browser**: Dropall si apre, o passa in primo piano, e lo aggiunge.
- **Scegli quali file** di un torrent scaricare, prima che parta.
- I torrent proseguono dopo un riavvio. Puoi continuare a condividere (seed), limitare l'upload e rimuovere un torrent con o senza i suoi file. Se sposti o cancelli un file scaricato, Dropall non lo riscarica da solo.
- **Liste di blocco** in stile PeerGuardian, aggiornate a ogni avvio: una pubblica, una tua o nessuna.
- L'installer per Windows può registrare Dropall per i link `magnet:` e i file `.torrent` (solo utente corrente); su Linux lo fa la voce del menu applicazioni. Su macOS, per ora, usa incolla, il menu o il trascinamento.

**Si integra nel tuo sistema**

- **Barra del titolo nello stile del sistema**: Windows, macOS, KDE, GNOME, Cinnamon, XFCE e COSMIC, chiara o scura; oppure quella nativa.
- **Area di notifica**: minimizza Dropall, o chiudilo mentre scarica, e continua a lavorare in secondo piano. Su Linux usa lo standard StatusNotifierItem (KDE, Xfce, Cinnamon e GNOME con l'estensione AppIndicator); senza area di notifica la finestra si minimizza e basta.
- Un avviso quando un download finisce o non riesce, una finestrella della velocità sempre in primo piano e un'azione quando è finito tutto (chiudi, sospendi o spegni, con 20 secondi per annullare).
- Proxy, avvio con il computer e modalità portatile (un file `portable.txt` accanto al programma).

**Pensa a tutto da solo, ma decidi tu**

- **Si prepara da solo**: al primo avvio scarica yt-dlp, ffmpeg e Deno (il runtime JavaScript che yt-dlp richiede per YouTube). A ogni avvio aggiorna yt-dlp, mp3rgain e la lista di blocco dei torrent.
- **Gli aggiornamenti di Dropall li decidi tu**: quando esce una nuova versione compare un avviso con *Aggiorna ora*, *Più tardi* e *Salta questa versione*. Non si installa niente finché non scegli. In *Impostazioni › Generali* puoi anche farli installare da soli, o spegnere il controllo. Su Linux l'aggiornamento funziona dall'AppImage.

### Come si comporta il download manager

- Accelera i download solo se il **server accetta più connessioni** e il suo limite è per
  connessione. Se il server ti dà già tutta la velocità della tua linea, o non supporta gli
  intervalli, non andrai più veloce (Dropall usa allora una sola connessione e lo scrive). Il
  «fino al 500 %» che alcuni programmi dichiarano è un caso migliore, non una promessa.
- Alcuni siti rifiutano molte connessioni insieme o chiedono un accesso: usa meno connessioni.
  I link che richiedono cookie o login non sono supportati.
- Il pianificatore funziona con Dropall **aperto**: se l'app è chiusa all'orario previsto non
  parte nulla. Se la apri quando l'orario è già dentro l'intervallo, la coda parte subito.
- Usalo solo per file che hai il diritto di scaricare.

### Come si comportano i torrent

- BitTorrent condivide dati con altre persone: mentre un torrent scarica (e mentre fa da seed, se lo scegli) il
  computer invia dati ad altri. Usa il limite di upload se serve e scarica solo contenuti che hai il diritto di
  scaricare e condividere.
- Per trovare i peer serve la rete: un link magnet cerca prima le informazioni del torrent tramite tracker e DHT,
  e può richiedere un po'. Lo stato mostra *Ricerca informazioni* finché non le trova.
- La prima volta firewall o router possono chiedere di Dropall; usa la porta 6881 e prova UPnP/NAT-PMP.

### Come funziona Spotify

Spotify cifra l'audio (DRM) e yt-dlp non lo scarica. Dropall legge soltanto i
**dati pubblici** del link (titolo e artista di brano, album o playlist), poi
**cerca lo stesso brano su YouTube** e scarica l'audio da lì. Quindi:

- il risultato è l'audio della versione YouTube, non il file originale Spotify;
- una playlist può mostrare al massimo circa 100 brani;
- se Spotify cambia la struttura delle sue pagine pubbliche, la lettura dei link
  può smettere di funzionare finché non si aggiorna Dropall.

> Usa Dropall solo per contenuti che hai il diritto di scaricare e nel rispetto
> del copyright e dei termini di servizio delle piattaforme. Vedi le [Avvertenze legali](#avvertenze-legali).

## Installazione

| Sistema | File dalla pagina *Releases* | Note |
|---|---|---|
| Windows (installer) | `Dropall-Setup-windows-x86_64.exe` | **consigliato**: installa solo per il tuo utente (nessun permesso di amministratore), aggiunge la voce nel menu Start e un disinstallatore, icona sul desktop facoltativa; quando c'è una nuova versione l'app ti avvisa e decidi tu; alla disinstallazione chiede se eliminare anche impostazioni e dati (i file scaricati non si toccano mai). SmartScreen può avvisare perché non è firmato |
| Windows (portatile) | `dropall-windows-x86_64.exe` | senza installazione: doppio clic e via |
| Linux | `dropall-linux-x86_64.AppImage` | `chmod +x` e doppio clic: al primo avvio Dropall aggiunge da solo la voce nel menu delle applicazioni, con la sua icona (l'aggiornamento da dentro il programma funziona solo dall'AppImage) |
| macOS | `Dropall-macos-universal.app.zip` (un'app sola per Apple Silicon e Intel) | decomprimi, trascina in *Applicazioni*; la prima volta tasto destro → Apri (l'app non è notarizzata). Se macOS la dichiara «danneggiata»: `xattr -cr /Applications/Dropall.app` |

**Gestori di pacchetti.** In [`packaging/`](packaging/) ci sono i modelli per winget, Homebrew e Flatpak, con i passaggi per pubblicarli e per firmare il codice in [`docs/PACKAGING.md`](docs/PACKAGING.md); nei cataloghi ufficiali non ci sono ancora. Una lista di controllo per provare Dropall su Windows, macOS e con lo screen reader è in [`docs/TEST.md`](docs/TEST.md).

Dati e strumenti scaricati stanno in:
Windows `%APPDATA%\Dropall\Dropall\data`, Linux `~/.local/share/dropall`,
macOS `~/Library/Application Support/org.Dropall.Dropall`.

## Creare una release

Le versioni per Windows, Linux e macOS si compilano **su GitHub**, in automatico
(`.github/workflows/release.yml`). Non serve nessun programma installato sul tuo PC.

### Preparazione (una volta sola)

1. Crea un repository su GitHub e caricaci il progetto (compresa la cartella `.github`).
2. Non serve modificare `Cargo.toml`: le versioni compilate da GitHub cercano gli
   aggiornamenti nel repository stesso da cui sono state compilate. (Solo se compili in
   locale, imposta `repository` in `Cargo.toml` con il tuo indirizzo GitHub.)
3. Su GitHub: *Settings → Actions → General → Workflow permissions* e scegli
   **Read and write permissions** (serve per creare tag e release).

### File prodotti (nomi da non cambiare: li cerca l'aggiornamento automatico)

| File | A cosa serve |
|---|---|
| `Dropall-Setup-windows-x86_64.exe` | installer Windows (nuove installazioni) |
| `dropall-windows-x86_64.exe` | Windows portatile, usato anche dagli aggiornamenti automatici |
| `dropall-linux-x86_64.AppImage` | Linux Intel/AMD |
| `dropall-linux-aarch64.AppImage` | Linux ARM (solo se il repository è pubblico) |
| `Dropall-macos-universal.app.zip` | macOS (Apple Silicon e Intel), prima installazione |
| `dropall-macos-aarch64` / `dropall-macos-x86_64` | macOS, usati dall'aggiornamento automatico |

### Se qualcosa va storto

- **«Permission denied» o «protected branch»** nel passo *prepare*: i permessi del
  punto 3 della preparazione mancano, oppure il ramo `main` è protetto e non accetta
  commit dal workflow. In quel caso alza la versione a mano e usa il metodo del tag.
- **«Process completed with exit code 126»**: un file di script ha perso il permesso
  di esecuzione nel caricamento (zip/Windows). Il workflow lancia già gli script con
  `bash`, quindi basta usare l'ultima versione dei file.
- **Avvisi «Node.js 20 is deprecated»**: sono solo avvisi di GitHub, non errori.
- **Una build fallisce**: apri il lavoro rosso, leggi l'errore (di solito è nelle
  ultime righe) e correggi il codice. La release non viene pubblicata a metà: esce solo
  se Windows, Linux e macOS riescono. Dopo la correzione, rilancia con una versione nuova
  (se il workflow ha già creato il tag, cancellalo da *Code → Tags* o usa il numero successivo).
- Il workflow **CI** gira a ogni push e controlla formattazione, avvisi e test su
  tutti e tre i sistemi, così gli errori si vedono prima della release.

## Accessibilità

Dropall rende la sua interfaccia disponibile agli screen reader tramite
[AccessKit](https://github.com/AccessKit/accesskit): Narrator e NVDA su Windows,
VoiceOver su macOS, Orca su Linux. Pulsanti, campi, elenchi e barre di avanzamento hanno nome
e ruolo, il campo del link ha un'etichetta, lo stato dei download è detto anche a parole
(in attesa, in corso, completato, non riuscito) e non solo con il colore, e tutto si
raggiunge da tastiera (Tab / Maiusc+Tab, Spazio o Invio). La dimensione del testo si
aumenta da *Impostazioni › Generali*. Se trovi qualcosa che uno screen reader non legge bene,
apri una segnalazione.

## Compilare in locale su Windows

Con Rust installato (<https://rustup.rs>) fai doppio clic su `packaging\windows\build.bat`:
crea `dropall-windows-x86_64.exe` e, se è installato [Inno Setup 6](https://jrsoftware.org/isinfo.php), anche
l'installer `Dropall-Setup-windows-x86_64.exe`.

## Compilare da sorgente

```bash
cargo run --release                      # avvio
cargo test                               # test unitari
packaging/linux/build-appimage.sh        # crea l'AppImage (Linux)
python3 scripts/make_icon.py             # rigenera le icone (serve Pillow)
```

Serve Rust 1.85+. Servono anche **CMake**, un compilatore C++17 e gli header di **Boost** (il motore torrent,
libtorrent, viene compilato dentro il programma; OpenSSL lo compila da sorgente il crate `openssl-src`, che richiede
`perl` e `make`: non serve OpenSSL di sistema). Imposta `DROPALL_BOOST_ROOT` su una cartella che contiene `boost/`,
oppure installa il pacchetto di sistema (`libboost-dev`, `brew install boost`). Su Windows usa il prompt
*x64 Native Tools* (MSVC) e i sorgenti di Boost. Per compilare senza torrent (senza CMake/Boost):
`cargo build --release --no-default-features`. Se Boost non si trova, lo script di build scarica gli header da solo (serve internet; con `DROPALL_BOOST_URL` si indica un mirror).

Prove con yt-dlp reale (facoltative):

```bash
DROPALL_YTDLP=/percorso/yt-dlp cargo test -- --ignored
```

Per forzare la lingua dell'interfaccia (prove): `DROPALL_LANG=it` oppure `DROPALL_LANG=en`.

## Struttura

| File | Compito |
|---|---|
| `src/app.rs` | interfaccia grafica (egui) |
| `src/downloader.rs` | costruisce i comandi yt-dlp, legge l'avanzamento, annulla |
| `src/dm.rs` | motore del download manager: più connessioni, code, pianificatore, limite |
| `src/app/legal.rs` | finestra delle avvertenze legali (al primo avvio, su richiesta e ogni 50 avvii) |
| `src/app/list.rs` | i pulsanti in alto, la tabella dei download e i dettagli |
| `src/app/add.rs` | la finestra Aggiungi download |
| `src/app/shell.rs` | barra laterale, menu, barra di stato, pagine Code e Impostazioni |
| `src/app/home.rs` | riconoscimento dei link, viste e riassunto di ciò che è in corso |
| `src/app/icons.rs` | le icone, disegnate a linee |
| `src/app/dm_tab.rs` | code, pianificatore e limite di velocità |
| `src/app/torrent_tab.rs` | opzioni dei torrent |
| `src/torrent.rs` | lato Rust del motore torrent (sessione, link, file `.torrent`) |
| `native/gt.cpp` | piccolo strato C++ su libtorrent |
| `third_party/libtorrent` | sorgenti di libtorrent (BSD-3-Clause), vedi *Licenza* |
| `src/tray.rs` | icona nell'area di notifica |
| `src/notify.rs` | avvisi di sistema quando un download finisce |
| `src/ipc.rs` | istanza unica: passa link magnet e file `.torrent` all'app già aperta |
| `src/menu.rs` | Linux: voce nel menu delle applicazioni e icona, create dall'AppImage al primo avvio |
| `src/tools.rs` | scarica/aggiorna yt-dlp, Deno, ffmpeg, mp3rgain |
| `src/blocklist.rs` | liste di blocco dei torrent: formati, copia salvata, aggiornamento all'avvio |
| `src/spotify.rs` | legge titolo/artista dai link Spotify |
| `src/selfupdate.rs` | aggiornamento dell'app |
| `src/config.rs` | impostazioni salvate |
| `src/i18n.rs` | lingua dell'interfaccia (italiano / inglese) |
| `docs/screenshots/` | screenshot usati in questo file e nelle note di rilascio |

## Problemi comuni

- **Non compare l'avviso di una nuova versione**: leggi la riga di stato in *Impostazioni › Informazioni*.
  Dice se Dropall è già aggiornato, se non c'è nessuna release (o il repository è privato: l'app non può
  leggerlo, serve un repository pubblico), se GitHub ha limitato le richieste o se la release non contiene il file per il
  tuo sistema. Il pulsante *Controlla aggiornamenti di Dropall* in *Impostazioni › Generali* rifà il controllo subito.
- **«Sign in to confirm you're not a bot» / video con restrizioni**: in
  *Impostazioni › Generali* scegli il browser da cui prendere i cookie.
- **macOS**: ffmpeg viene scaricato in versione Intel (su Apple Silicon usa
  Rosetta); se hai Homebrew (`brew install ffmpeg`) viene usato quello.
- **Linux senza AppImage** (binario avviato a mano): funziona, ma l'app non
  può sostituire se stessa; mostra solo il link alla nuova release.

## Avvertenze legali

Questa sezione è un'informazione per gli utenti, **non una consulenza legale**. Se hai bisogno di
certezze sulla tua situazione, chiedi a un avvocato del tuo Paese.

**Cos'è Dropall.** Uno strumento di download libero e open source. Non ospita, non cerca, non
indicizza e non distribuisce contenuti, non ha un catalogo e non aggira il DRM né altre misure di
protezione tecnica. Scarica solo gli indirizzi che *tu* gli indichi, usando
[yt-dlp](https://github.com/yt-dlp/yt-dlp) (video e musica), il normale HTTP(S) (file) e
[libtorrent](https://github.com/arvidn/libtorrent) (BitTorrent).

**Cosa ci si aspetta da te.**

- Scarica e condividi solo contenuti che hai il diritto di scaricare: tuoi, di pubblico dominio,
  con una licenza che lo permette (per esempio Creative Commons) o con il permesso del titolare dei diritti.
- Rispetta il diritto d'autore e i termini di servizio dei siti che usi. YouTube, Spotify e altre
  piattaforme possono vietare il download nei loro termini: quei termini vincolano te, non Dropall.
- Spotify: Dropall legge solo i dati pubblici del link (titolo, artista) e cerca lo stesso brano su
  YouTube. Questo non rende lecito scaricare opere protette.
- Torrent: mentre scarichi condividi anche con gli altri, e il tuo indirizzo IP è visibile agli altri
  partecipanti. Dropall non è un servizio di anonimato. Nelle impostazioni puoi limitare o disattivare la condivisione.
- Le leggi cambiano da Paese a Paese (eccezioni per la copia privata, sanzioni e così via). Informati su quelle che valgono per te.

**Cosa fanno gli autori.** Non approvano la violazione del diritto d'autore, non danno supporto per
scaricare da fonti illecite e non aggiungono funzioni pensate per specifici siti pirata. Il software è
fornito «così com'è», senza garanzie di alcun tipo; nei limiti consentiti dalla legge gli autori non
rispondono di danni o conseguenze legali derivanti dal suo uso (vedi la licenza, sezioni 15 e 16).

**Nell'app.** Al primo avvio devi leggere l'avviso e confermare che userai Dropall solo per contenuti
che hai il diritto di scaricare; fino ad allora i download sono disattivati. L'avviso resta consultabile da
*Avvertenze legali* in *Impostazioni › Informazioni*, e ricompare ogni 50 avvii come promemoria.

**Titolari dei diritti.** Dropall non ospita contenuti, quindi in questo repository non c'è nulla da
rimuovere. Se ritieni che il codice stesso violi i tuoi diritti, apri una segnalazione (issue) nel repository.

## Licenza

Dropall è software libero, rilasciato con la
[Licenza Pubblica Generica GNU v3.0 o successive](https://www.gnu.org/licenses/gpl-3.0.html)
(`GPL-3.0-or-later`); vedi `LICENSE`. Puoi usarlo, studiarlo, condividerlo e modificarlo; se
distribuisci versioni modificate, devi rilasciarle con la stessa licenza e con i sorgenti.

### Software di terzi

La funzione torrent include [libtorrent](https://github.com/arvidn/libtorrent) 2.0 (BSD 3-Clause, © Arvid Norberg e
collaboratori; i sorgenti sono in `third_party/libtorrent`), gli header C++ di Boost (Boost Software License 1.0) e
OpenSSL 3 (Apache License 2.0), tutti compilati nel programma e compatibili con la GPL-3.0-or-later. I testi delle licenze sono in
`THIRD_PARTY_LICENSES.txt`, si leggono nell'app (*Licenze e crediti*) e sono inclusi in ogni download.
