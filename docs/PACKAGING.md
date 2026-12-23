# Distribuzione di Dropall

Questa cartella spiega come far arrivare Dropall nei gestori di pacchetti e come firmare il codice.
I modelli sono in `packaging/`; dopo ogni release si riempiono con:

```
packaging/update-manifests.sh 0.28.0     # scrive i file pronti in packaging/out/
```

Lo script scarica i file della release, calcola gli SHA-256 e sostituisce versione e impronte.

## winget (Windows)

1. Dopo la release, esegui lo script e prendi `packaging/out/Dropall.Dropall.yaml`.
2. Convalida con `winget validate` su un PC Windows e prova `winget install --manifest <file>`.
3. Invia il file con una pull request a https://github.com/microsoft/winget-pkgs (cartella `manifests/d/Dropall/Dropall/<versione>/`). In alternativa usa lo strumento `wingetcreate`.
4. Per gli aggiornamenti successivi basta `wingetcreate update Dropall.Dropall --version <v> --urls <url dell'installer> --submit`.

L'installer di Dropall è Inno Setup, per l'utente corrente: winget lo installa in modalità silenziosa senza chiedere i permessi di amministratore.

## Homebrew (macOS)

1. Esegui lo script e prendi `packaging/out/dropall.rb`.
2. Prova in locale: `brew install --cask ./packaging/out/dropall.rb`.
3. Per averlo con `brew install --cask dropall` serve un repository «tap» tuo (`marcogiannini/homebrew-dropall`) con il file in `Casks/dropall.rb`; gli utenti poi usano `brew tap marcogiannini/dropall`. Per entrare nel tap ufficiale `homebrew-cask` il programma deve avere abbastanza notorietà e la app deve essere firmata e notarizzata.

## Flatpak / Flathub (Linux)

`io.github.marcogiannini.Dropall.yml` è solo una **bozza**: usa l'AppImage già pubblicata (`extra-data`). Flathub di norma preferisce compilare dai sorgenti, quindi prima di inviarla serve:

- un manifest che compili con `cargo` (con i sorgenti delle dipendenze generati da `flatpak-cargo-generator`) e con libtorrent;
- l'icona e il file `.desktop` installati con l'ID `io.github.marcogiannini.Dropall`;
- le schermate nel file `metainfo.xml`.

Finché non è fatto, l'AppImage resta il modo consigliato per Linux.

## Firma del codice

Senza firma, Windows mostra l'avviso SmartScreen e macOS blocca l'app con Gatekeeper alla prima apertura.

**Windows.** Per i progetti open source esiste la firma gratuita di SignPath Foundation (https://signpath.org/): si fa la richiesta per il repository, e dopo l'approvazione si aggiunge alla build il passo di firma di SignPath. Il passo va scritto quando arrivano le credenziali (organizzazione, progetto e token), perché dipende da quelle.

**macOS.** Servono l'iscrizione ad Apple Developer Program (a pagamento), un certificato «Developer ID Application» e la notarizzazione con `notarytool`. I segreti vanno nei *secrets* del repository; nella build `release.yml` si aggiunge `codesign` prima dello zip e `xcrun notarytool submit --wait` dopo.

**Linux.** L'AppImage può essere firmata con GPG (`appimagetool --sign`), ma non è richiesto.
