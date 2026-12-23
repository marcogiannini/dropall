# Dropall

**Un solo programma per scaricare tutto: video, musica, file e torrent.**

[English](README.md) · **Italiano**

<p align="center">
  <img src="docs/screenshots/it-home.png" alt="Dropall: un solo campo per ogni link e un'unica lista di download" width="560">
</p>

Dropall è un programma gratuito e semplice per scaricare ciò che ti serve da internet. Incolli un link, premi un pulsante e al resto pensa lui:

- **Video e musica** da YouTube e Spotify, nel formato e nella qualità che preferisci.
- **Qualsiasi file** da un indirizzo web, più veloce grazie a più connessioni insieme, con code che puoi pianificare.
- **Torrent**: incolla un link magnet, apri un file `.torrent` oppure clicca un link magnet nel browser.

> **Usalo con responsabilità.** Dropall è uno strumento neutro: non ospita né distribuisce nulla. Scarica e condividi solo contenuti che hai il diritto di scaricare: tuoi, di pubblico dominio, con una licenza che lo permette o con il permesso del titolare. Sei tu il responsabile di ciò che scarichi. Vedi le [Avvertenze legali](#avvertenze-legali).

Funziona su **Windows, Linux e macOS**, è piccolo e leggero (l'AppImage per Linux pesa circa 4 MB), parla **italiano o inglese** in base al tuo sistema e si aggiorna da solo.

<table>
  <tr>
    <td><img src="docs/screenshots/it-home.png" alt="Download: elenco a sinistra e dettaglio del selezionato a destra" width="100%"></td>
    <td><img src="docs/screenshots/it-link.png" alt="Tre passi: link, cosa vuoi, cartella" width="100%"></td>
    <td><img src="docs/screenshots/it-settings.png" alt="Impostazioni: cartelle e formati predefiniti" width="100%"></td>
  </tr>
  <tr>
    <td align="center"><sub>Elenco e dettaglio</sub></td>
    <td align="center"><sub>Tre passi: link, formato, cartella</sub></td>
    <td align="center"><sub>Impostazioni</sub></td>
  </tr>
</table>

## Novità

- **Scorciatoie da tastiera e partenza più chiara.** Ctrl+1…4 cambiano pagina e Ctrl+Invio avvia il download; cambiando pagina il focus va al suo inizio, così chi usa la tastiera o uno screen reader sa dove si trova. Sotto il campo del link una riga mostra sempre dove e come verrà scaricato (cartella, formato, limite di velocità), con un pulsante *Cambia* per modificarlo lì.
- **Download in tre passi.** Incolla il link, scegli cosa vuoi (solo la musica, il video o altro), scegli la cartella e premi un solo grande pulsante. Nelle finestre larghe un pannello *Sta scaricando* mostra cosa è in corso.
- **Nuovo elenco download, «Bussola».** A sinistra una lista compatta, a destra il dettaglio del download scelto (stato, velocità, dimensione) con i suoi pulsanti.
- **Barra del titolo nello stile del sistema.** Windows, macOS, KDE, GNOME, Cinnamon, XFCE e COSMIC hanno ciascuno il proprio aspetto e seguono il tema chiaro o scuro del sistema; dalle impostazioni si torna alla barra nativa.
- **Strumenti in finestre separate.** Anteprima, file di una pagina web, controllo del file e scelta dei file di un torrent si aprono in finestre di sistema a parte, come in un classico gestore di download (si può disattivare), e una finestrella sempre in primo piano mostra la velocità con il grafico.
- **Iscrizioni, sottotitoli e playlist a scelta.** Iscriviti a un canale o a una playlist e Dropall scarica solo i video nuovi; dall'anteprima scegli quali video di una playlist scaricare; aggiungi sottotitoli (dentro il video o a parte) e capitoli; ordina i file in una cartella per canale o per sito.
- **Frecce nell'elenco.** Su, giù, Pag su, Pag giù, Inizio e Fine si spostano tra i download e l'elenco scorre di conseguenza.
- **Scegli i file di un torrent.** Torrent e magnet mostrano prima l'elenco dei file e scaricano solo quelli che scegli. Dropall controlla anche lo spazio libero prima di scaricare e salta i link già presenti nell'elenco.
- **Gli aggiornamenti li decidi tu.** Dropall ti avvisa quando c'è una nuova versione e scegli: *Aggiorna ora*, *Più tardi* o *Salta questa versione*. L'installazione automatica è ora un'opzione nelle impostazioni.
- **Più file insieme.** Scegli quanti file scaricare contemporaneamente e, quando ne aggiungi più di uno, il programma chiede se avviarli tutti subito o solo il primo, mettendo gli altri in coda. L'elenco è ora diviso in gruppi (Sta scaricando, In coda, Finiti, Con errori).
- **Tante piccole comodità.** La cronologia di video e musica resta dopo la chiusura, i download interrotti ripartono da soli, il controllo del file (SHA-256), gli stili per il nome dei file, la proposta del link negli appunti, il limite di velocità a orari, l'*Anteprima…* prima di scaricare, esporta/importa impostazioni, alto contrasto e animazioni ridotte, e il menu col clic destro sull'elenco.
- **Un'unica app per tutti i Mac.** `Dropall-macos-universal.app.zip` funziona sia sui Mac con chip Apple sia su quelli Intel.
- **Cancella cronologia, velocità e tempo che manca.** Un pulsante *Cancella cronologia…* sopra l'elenco toglie tutti i download finiti o non riusciti (i file restano nella loro cartella). Il riquadro *Sta scaricando* mostra velocità e tempo che manca di ogni download, e lo stesso si vede passando il mouse sull'icona nell'area di notifica.
- **Barra laterale più ordinata.** Il tipo di file (video e musica, documenti, compressi…) sta in una sezione chiusa sotto le viste: mostra il tipo scelto e si apre con un clic.
- **Scegli quando partono i file.** Quando aggiungi dei file puoi scegliere *Subito*, *Stasera alle 22* oppure *Dopo gli altri*. L'elenco ha anche la vista *In coda*, e nel dettaglio di un file scaricato con più connessioni vedi l'avanzamento di ognuna.
- **Nuovo elenco, «Sintesi».** A sinistra le viste (Tutti, In corso, Completati, Con errori) e il tipo di file (video e musica, documenti, compressi, programmi, immagini, torrent); al centro un solo elenco con la ricerca; a destra i dettagli del download scelto. Nelle finestre strette le viste diventano una riga di pulsanti.
- **Barra dei comandi e scorciatoie.** Premi Ctrl+K e scrivi cosa vuoi fare (pausa o ripresa di tutto, cerca, importa un elenco, apri la cartella…). F1 elenca tutte le scorciatoie, Ctrl+F cerca nell'elenco dei download.
- **File di una pagina web, importa ed esporta.** Incolla l'indirizzo di una pagina e scegli quali file scaricare; importa o esporta elenchi di link in un file di testo; se vuoi, smista i file in cartelle per tipo (Video, Musica, Documenti…).
- **Rete e sistema.** Proxy (di sistema, nessuno o personalizzato), avvio con il computer, modalità portatile (un file `portable.txt` accanto al programma), il pulsante *Segnala un problema* e un'azione quando finiscono tutti i download (chiudi, sospendi o spegni, con 20 secondi per annullare).
- **Coda per i video.** Puoi aggiungere nuove playlist e link di video mentre un altro elenco sta ancora scaricando: restano *In coda*, partono da soli uno dopo l'altro e puoi toglierli dalla coda.
- **Le novità dopo ogni aggiornamento.** Dopo che Dropall si è aggiornato, una finestra elenca cosa è cambiato rispetto all'ultima versione che usavi. Puoi riaprirla quando vuoi dal pulsante *Novità* in fondo alla pagina.
- **Annunci per gli screen reader.** Dropall ora dice a voce, tramite lo screen reader, quando un download finisce o non riesce, senza che tu debba spostarti sulla sua riga. Nelle *Impostazioni* puoi scegliere: spenti, solo fine ed errori (il predefinito), oppure anche l'avanzamento al 25%, 50% e 75%.
- **Più chiaro con gli screen reader.** I pulsanti di ogni riga degli elenchi ora dicono a quale download si riferiscono («Pausa: film-in-hd.mkv», «Altro: film-in-hd.mkv») invece del solo «Pausa» o «Altro», e il titolo di ogni pagina viene letto come intestazione.
- **Più playlist insieme.** Incolla quanti link di playlist vuoi: ognuna viene scaricata per intero, una dopo l'altra, in una cartella col nome della playlist, e nella sua riga compare il nome della playlist. Un link che indica una playlist (non un singolo video) si scarica intero anche con la casella *Scarica l'intera playlist* spenta.
- **Arancio e nero.** Il tema scuro è ora nero e grafite con accenti arancioni, al posto del verde petrolio.
- **Gli avvisi dicono Dropall.** Su Windows il messaggio che compare a fine download mostra il nome e l'icona di Dropall invece di «Windows PowerShell».
- **Predefiniti nelle Impostazioni, modifiche per singolo download.** Nelle *Impostazioni* trovi ora le cartelle predefinite (video e musica, file, torrent), il formato di video e audio, il bitrate (192 kbps di serie, un buon valore medio), la normalizzazione del volume con mp3rgain (guadagno per brano con protezione dalla distorsione, modalità album facoltativa) e il limite di velocità. Nella schermata *Scarica* ogni download parte da quei valori e puoi cambiare cartella, formato, bitrate, opzioni di mp3rgain e limite di velocità solo per quel download. Il limite per singolo download vale per video, musica e file, non per i torrent. Chi aveva già scelto un bitrate lo conserva.
- **Un nuovo aspetto, con una barra laterale.** Dropall ha ora una barra laterale con *Scarica*, *Code*, *Torrent* e *Impostazioni*, un tema scuro più sobrio verde-petrolio e arancione, e una tabella per i download: una riga per ciascuno con nome, tipo, dimensione, velocità e stato, una sottile linea arancione per l'avanzamento e un menu **Altro** per pausa, spostamento, apertura della cartella e rimozione. Le code dei file e le opzioni dei torrent non sono più nascoste nelle impostazioni.
- **Liste di blocco per i torrent.** Dropall può rifiutare le connessioni dagli indirizzi di una lista di blocco in stile PeerGuardian (organizzazioni anti-P2P, spam, malware e fonti di attacchi). Una lista pubblica, aggiornata ogni giorno, viene caricata all'apertura e riscaricata da Internet a ogni avvio; se sei offline usa l'ultima copia salvata. Nelle opzioni dei torrent puoi scegliere una lista tua (un indirizzo o un file in formato `.p2p`, `ipfilter.dat` di eMule o semplici IP, anche `.gz` o `.zip`) oppure spegnerla.
- **Lo stesso volume per tutta la musica.** Quando scarichi audio in MP3 o M4A, Dropall può portare tutti i brani allo stesso volume con [mp3rgain](https://github.com/M-Igashi/mp3rgain), senza ricodificarli e quindi senza perdere qualità. mp3rgain si scarica e si aggiorna da solo a ogni avvio, come yt-dlp. Si disattiva accanto al formato audio.
- **Un avviso quando un download finisce.** Dropall mostra una notifica di sistema (un avviso su Windows, un banner nel Centro notifiche su macOS, una notifica del desktop su Linux) quando un video, un file o un torrent è completato o non è riuscito, anche con la finestra nascosta nell'area di notifica. Se ne finiscono più d'uno insieme ricevi un solo avviso. Si disattiva con la casella *Avvisami quando un download è finito* nelle *Impostazioni*.
- **L'avanzamento subito sotto Scarica.** I download attivi stanno in un pannello «In corso» appena sotto il pulsante Scarica; quando finiscono passano in uno «Storico» con i filtri *Tutti / Completati / Con errori*.
- **Un promemoria legale discreto.** Dopo aver accettato le avvertenze, Dropall le mostra di nuovo ogni 50 avvii, con un semplice pulsante «Ho capito».
- **Arrivano i torrent.** I torrent funzionano come tutto il resto: incolla link magnet o indirizzi `.torrent`, apri i file `.torrent` dal computer (o trascinali sulla finestra), oppure clicca un link magnet nel browser e Dropall se ne occupa. Funziona con [libtorrent](https://github.com/arvidn/libtorrent).
- **Scarica anche mentre non lo vedi.** Minimizza Dropall e va nell'area di notifica: video, file e torrent continuano a scaricare.
- **Sai sempre a che punto sei:** ogni barra di avanzamento mostra la percentuale.
- **Un solo campo per tutto.** Niente più schede separate per video, file e torrent: incolli un link qualsiasi e Dropall capisce da solo se è un video, un file o un torrent, poi mostra solo le opzioni che servono. I download in corso stanno subito sotto il pulsante Scarica, con lo storico di quelli finiti più sotto.
- **Aspetto scuro e flat.** Interfaccia scura con accento arancione e contrasto alto, una nuova icona flat e tutto funziona sempre con gli screen reader.
- **Avvertenze legali.** Al primo avvio Dropall chiede di leggere e accettare un breve avviso sull'uso responsabile; si può rileggere in qualsiasi momento dal fondo della finestra. Vedi le [Avvertenze legali](#avvertenze-legali).
- **Nuovo nome e nuova icona:** il programma ora si chiama Dropall.
- **Installer per Windows** (`Dropall-Setup-windows-x86_64.exe`): si installa solo per il tuo utente, senza diritti di amministratore, con voce nel menu Start e disinstallatore. L'`.exe` portatile resta disponibile.
- **Download manager** per qualsiasi file `http(s)`: fino a 16 connessioni per file, code, pianificatore e un limite di velocità condivisibile.
- **Le playlist** finiscono in una cartella col nome della playlist.
- **Aggiornamenti automatici** all'avvio, con una riga che dice com'è andato il controllo. Su Windows e macOS la vecchia versione viene solo rinominata accanto al programma (`.old`) e cancellata al riavvio: niente file eseguibili temporanei in `Temp`, che alcuni antivirus segnalavano per errore.
- **Supporto per screen reader** su Windows, macOS e Linux, barra del titolo che segue il tema del sistema e testo selezionato più leggibile.

## Cosa fa

**Video e musica**

- Video in MP4, MKV o WebM, con la qualità massima che vuoi (fino a 4K).
- Audio in MP3, M4A (AAC), Opus, OGG Vorbis, FLAC o WAV, con scelta del bitrate.
- Puoi incollare più link insieme (uno per riga) e scegliere dove salvare i file.
- Le playlist vanno in una cartella col nome della playlist, con file chiamati `1 - Titolo.mp4`, `2 - Titolo.mp4`…
- Copertina e metadati vengono inseriti nei file.
- Una coda con avanzamento in tempo reale, percentuale su ogni barra e pulsante **Annulla**.

**Qualsiasi file (download manager)**

- **Più connessioni per file** (da 1 a 16): il file viene diviso in blocchi scaricati in parallelo. Quanto si guadagna dipende dal server (vedi sotto).
- **Code**: quante ne vuoi. Ognuna scarica i suoi file uno dopo l'altro, nell'ordine dell'elenco; puoi spostare, mettere in pausa, riprendere, riprovare e rimuovere.
- **Pianificatore**: una coda può partire e fermarsi da sola agli orari e nei giorni che scegli, anche a cavallo della mezzanotte.
- **Limite di velocità**: un solo tetto per tutti i download (anche video e musica), così gli altri possono usare la rete.
- Pausa e ripresa funzionano anche dopo aver chiuso l'app, se il server lo permette.

**Torrent**

- Tre modi per aggiungere un torrent: incolla **link magnet** o indirizzi `.torrent` (uno per riga); **apri un file `.torrent`** con il pulsante, trascinandolo sulla finestra o con «Apri con»; oppure clicca un **link magnet nel browser**: Dropall si apre, o passa in primo piano se è già in esecuzione, e lo aggiunge.
- I torrent proseguono dopo un riavvio. Puoi continuare a condividere (seed) dopo il download, limitare la velocità di invio (per il download vale il limite condiviso) e rimuovere un torrent con o senza i suoi file.
- L'installer per Windows può registrare Dropall per i link `magnet:` e i file `.torrent` (solo utente corrente); su Linux lo fa la voce del menu applicazioni. Su macOS, per ora, usa incolla, il pulsante di apertura o il trascinamento.

**Area di notifica**

- Con l'opzione nelle *Impostazioni* (attiva di default), minimizzando Dropall si nasconde nell'area di notifica mentre tutto continua a scaricare. Lo stesso accade se chiudi la finestra mentre c'è qualcosa in download. Clicca l'icona per riaprire la finestra; il menu ha *Mostra* ed *Esci*.
- Su Linux usa lo standard StatusNotifierItem (KDE, Xfce, Cinnamon e GNOME con l'estensione AppIndicator). Se il tuo desktop non ha un'area di notifica, la finestra si minimizza e basta.

**Pensa a tutto da solo**

- **Si prepara da solo**: al primo avvio scarica yt-dlp, ffmpeg e Deno
  (il runtime JavaScript che yt-dlp richiede per YouTube); a ogni avvio
  controlla se esiste un yt-dlp più recente e lo aggiorna. Lo stesso vale per mp3rgain e per la
  lista di blocco dei torrent.
- **Si aggiorna da solo**: a ogni avvio, subito (senza aspettare il resto), guarda l'ultima
  release GitHub e, se è più recente, la scarica, sostituisce l'app e la riavvia.
  La pagina *Impostazioni* dice sempre com'è andato il controllo.
  Su Linux funziona dall'AppImage; si può disattivare nelle opzioni avanzate.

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
| Windows (installer) | `Dropall-Setup-windows-x86_64.exe` | **consigliato**: installa solo per il tuo utente (nessun permesso di amministratore), aggiunge la voce nel menu Start e un disinstallatore, icona sul desktop facoltativa; poi l'app si aggiorna da sola; alla disinstallazione chiede se eliminare anche impostazioni e dati (i file scaricati non si toccano mai). SmartScreen può avvisare perché non è firmato |
| Windows (portatile) | `dropall-windows-x86_64.exe` | senza installazione: doppio clic e via |
| Linux | `dropall-linux-x86_64.AppImage` | `chmod +x` e doppio clic (l'auto-aggiornamento funziona solo da AppImage) |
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
aumenta dalle opzioni avanzate. Se trovi qualcosa che uno screen reader non legge bene,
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
| `src/app/home.rs` | pagina Scarica: campo intelligente, filtri e liste dei download in corso e dello storico |
| `src/app/shell.rs` | barra laterale e pagine Code, Torrent e Impostazioni |
| `src/app/table.rs` | la tabella dei download: colonne, linea di avanzamento, pulsanti delle righe |
| `src/app/dm_tab.rs` | righe dei file, code, pianificatore e limite di velocità |
| `src/app/torrent_tab.rs` | righe dei torrent e opzioni |
| `src/torrent.rs` | lato Rust del motore torrent (sessione, link, file `.torrent`) |
| `native/gt.cpp` | piccolo strato C++ su libtorrent |
| `third_party/libtorrent` | sorgenti di libtorrent (BSD-3-Clause), vedi *Licenza* |
| `src/tray.rs` | icona nell'area di notifica |
| `src/notify.rs` | avvisi di sistema quando un download finisce |
| `src/ipc.rs` | istanza unica: passa link magnet e file `.torrent` all'app già aperta |
| `src/tools.rs` | scarica/aggiorna yt-dlp, Deno, ffmpeg, mp3rgain |
| `src/blocklist.rs` | liste di blocco dei torrent: formati, copia salvata, aggiornamento all'avvio |
| `src/spotify.rs` | legge titolo/artista dai link Spotify |
| `src/selfupdate.rs` | aggiornamento automatico dell'app |
| `src/config.rs` | impostazioni salvate |
| `src/i18n.rs` | lingua dell'interfaccia (italiano / inglese) |
| `docs/screenshots/` | screenshot usati in questo file e nelle note di rilascio |

## Problemi comuni

- **L'aggiornamento automatico non parte**: leggi la riga di stato in *Impostazioni → Strumenti*.
  Dice se Dropall è già aggiornato, se non c'è nessuna release (o il repository è privato:
  l'app non può leggerlo, serve un repository pubblico), se GitHub ha limitato le richieste,
  o se la release non contiene il file per il tuo sistema. Il pulsante *Controlla
  aggiornamenti di Dropall* nelle opzioni avanzate rifà il controllo subito. Dopo un
  aggiornamento l'app si riavvia una volta sola e non si aggiorna di nuovo in quella
  esecuzione, per evitare cicli.

- **«Sign in to confirm you're not a bot» / video con restrizioni**: in
  *Opzioni avanzate* scegli il browser da cui prendere i cookie.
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
*Avvertenze legali* in *Impostazioni → Informazioni*, e ricompare ogni 50 avvii come promemoria.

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
