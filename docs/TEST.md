# Lista di controllo per provare Dropall

Serve per le prove che non si possono fare da un computer di sviluppo: Windows, macOS e screen reader.
Annota per ogni punto «ok» o cosa è successo, e mandami l'elenco.

## 1. Installazione e primo avvio (Windows e macOS)

- [ ] L'installer (Windows) o l'app (macOS) si apre senza errori; Windows mostra l'avviso SmartScreen?
- [ ] Il programma parte e la finestra si vede intera (1280×800 o più piccola se lo schermo è piccolo)
- [ ] L'icona nella tray (Windows) o nella barra dei menu (macOS) compare e il passaggio del mouse mostra il testo
- [ ] Impostazioni → «Avvia con il computer»: dopo il riavvio parte da solo

## 2. Download di file

- [ ] Ctrl+V sull'elenco con un link negli appunti: si apre «Aggiungi download» con il link già scritto
- [ ] Mentre un file scarica, nella cartella si chiama `nome.est.dropall`; alla fine resta solo `nome.est`
- [ ] Lo stesso per un torrent; un video a metà sta in `Incompleti.dropall`, che sparisce alla fine
- [ ] Pausa, chiudi e riapri Dropall, Riprendi: continua da dove era rimasto (anche un video)
- [ ] Scegli più righe con Maiusc+clic e premi Canc: compare una sola conferma
- [ ] Incolla 3 link a file e premi «Scarica 3 link»: compare «Più file da scaricare»
- [ ] «Inizia subito tutti insieme»: i tre file vanno insieme
- [ ] «Inizia solo il primo»: gli altri stanno in coda e partono uno dopo l'altro
- [ ] Incolla di nuovo un link già presente: compare l'avviso «già presenti»
- [ ] Scegli una cartella su un disco quasi pieno: compare «Spazio insufficiente»
- [ ] Clic destro su una riga: si apre il menu con i comandi

## 3. Torrent

- [ ] Aggiungi un torrent o un magnet: si apre «Scegli i file da scaricare»
- [ ] Deseleziona un file, premi «Scarica la selezione»: la dimensione totale della riga corrisponde ai file scelti
- [ ] Chiudi la finestra con «Più tardi», poi riaprila da «Scegli i file…»
- [ ] Sposta o cancella un file scaricato da un torrent, chiudi e riapri Dropall: la riga dice «Spostato o cancellato» e non si scarica nulla; «Scarica di nuovo» lo riprende
- [ ] Chiudi e riapri Dropall: un torrent senza scelta chiede di nuovo i file
- [ ] Doppio clic su un file `.torrent` e un link `magnet:` dal browser aprono Dropall (su macOS non è ancora previsto)
- [ ] Windows: dopo l'installazione i file `.torrent` e `.dropall` hanno la loro icona in Esplora file, diversa da quella del programma

## 4. Video e musica

- [ ] «Anteprima…» su un video: titolo, durata e qualità
- [ ] «Anteprima…» su una playlist: elenco con caselle; «Aggiungi i N video scelti» scarica solo quelli
- [ ] Sottotitoli `it,en` con «dentro il video»: il file ha i sottotitoli
- [ ] «Una cartella per canale»: il video finisce in una cartella col nome del canale
- [ ] Iscrizione a un canale: «Controlla adesso» scarica solo gli ultimi 3 video; la seconda volta solo i nuovi

## 5. Finestre separate e widget

- [ ] «Anteprima», «File di una pagina web», «Controlla il file» e «Scegli i file» si aprono in una finestra di sistema a parte, spostabile
- [ ] Chiudere la finestra a parte non chiude Dropall
- [ ] Spegni «Apri gli strumenti in finestre separate»: tornano dentro la finestra principale
- [ ] Accendi la finestrella della velocità: sta sempre sopra le altre e il grafico si muove; chiudendola l'opzione si spegne

## 6. Aggiornamenti

- [ ] Quando c'è una versione nuova compare l'avviso con «Aggiorna ora», «Più tardi», «Salta questa versione»
- [ ] «Più tardi»: l'avviso diventa il pulsante «Nuova versione X»
- [ ] «Salta questa versione»: l'avviso non ricompare; «Controlla aggiornamenti» lo mostra comunque
- [ ] «Aggiorna ora»: si scarica, si installa e il programma riparte

## 7. Screen reader (NVDA, JAWS o Narrator su Windows; VoiceOver su macOS; Orca su Linux)

Prova con il programma aperto e solo la tastiera.

- [ ] Tab percorre in ordine logico: barra in alto, barra laterale, elenco, dettagli
- [ ] Ogni pulsante viene letto con un nome comprensibile (non «pulsante» e basta)
- [ ] I gruppi dell'elenco («In corso», «In coda», «Completati») dicono se sono aperti o chiusi
- [ ] Le righe dell'elenco leggono nome, stato e percentuale
- [ ] Frecce su/giù spostano la selezione nell'elenco; Invio apre il file, Spazio mette in pausa
- [ ] Le finestre (Anteprima, Scegli i file…) si annunciano quando si aprono e il focus va dentro
- [ ] I messaggi brevi («N link già presenti…», «Impostazioni esportate») vengono annunciati
- [ ] Le caselle e i campi numerici nelle impostazioni hanno un nome (per esempio «File scaricati insieme»)
- [ ] Alto contrasto: testo leggibile ovunque, nessuna scritta grigia sul nero che si perde
- [ ] «Riduci le animazioni» spegne le animazioni

Per ogni cosa che non va indica: programma di lettura usato, sistema, cosa hai fatto e cosa è stato letto.
