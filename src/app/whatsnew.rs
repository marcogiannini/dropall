// SPDX-License-Identifier: GPL-3.0-or-later
//! Finestra «Novità»: dopo un aggiornamento mostra cosa è cambiato dall'ultima versione vista.
use super::App;
use crate::tr;
use eframe::egui::{self, RichText};

/// Una versione con le sue novità, in italiano e in inglese.
pub(super) struct Entry {
    pub version: &'static str,
    pub it: &'static [&'static str],
    pub en: &'static [&'static str],
}

/// Dalla più recente alla più vecchia. Ad ogni versione si aggiunge qui la sua voce.
pub(super) const ENTRIES: &[Entry] = &[
    Entry {
        version: "0.29.2",
        it: &[
            "Torrent: se sposti o cancelli un file scaricato, Dropall non lo riscarica più da solo al riavvio. Il torrent resta fermo con la scritta «Spostato o cancellato»; se rivuoi il file c'è «Scarica di nuovo».",
            "Nuova icona: una goccia con la freccia di download, più leggibile anche quando è piccola.",
            "Windows e Linux: icone dedicate per i file .torrent e per i download incompleti (.dropall). Su Windows compaiono dopo aver eseguito di nuovo l'installer; su Linux, per i .torrent, resta l'icona del tuo tema se ne ha una.",
        ],
        en: &[
            "Torrents: if you move or delete a downloaded file, Dropall no longer downloads it again by itself on the next start. The torrent stays stopped and says “Moved or deleted”; if you want the file back, use “Download again”.",
            "New icon: a drop with the download arrow, easier to recognise even when it is small.",
            "Windows and Linux: dedicated icons for .torrent files and for unfinished downloads (.dropall). On Windows they appear after running the installer again; on Linux, .torrent files keep your theme's icon if it has one.",
        ],
    },
    Entry {
        version: "0.29.1",
        it: &[
            "Linux: al primo avvio l'AppImage aggiunge da sola la voce nel menu delle applicazioni, con la sua icona. Se sposti il file la voce si aggiorna; se la togli non ritorna.",
            "Linux: «Avvia Dropall con il computer» ora funziona anche con l'AppImage. Se l'avevi già attivato si corregge da solo.",
        ],
        en: &[
            "Linux: on first launch the AppImage adds its own entry and icon to the applications menu. If you move the file the entry is updated; if you remove it, it does not come back.",
            "Linux: “Start Dropall with the computer” now works with the AppImage too. If you had already turned it on, it fixes itself.",
        ],
    },
    Entry {
        version: "0.29.0",
        it: &[
            "Interfaccia rifatta: in alto i pulsanti Aggiungi, Riprendi, Pausa, Elimina e Apri cartella; a sinistra gli stati e i tipi di file; al centro una tabella con dimensione, avanzamento, velocità e tempo che manca; in basso i dettagli del download scelto.",
            "Per scaricare basta incollare il link con Ctrl+V in qualunque punto dell'elenco, o premere Aggiungi: se hai appena copiato un link lo trovi già scritto.",
            "I file non ancora completi si riconoscono: finiscono con «.dropall» (per esempio «film.mkv.dropall») e prendono il loro nome solo quando sono interi. Vale per i file e per i torrent; i video a metà stanno nella cartella «Incompleti.dropall».",
            "Video e musica si possono mettere in pausa e riprendere da dove erano rimasti, anche dopo aver chiuso Dropall, e quelli non riusciti si riprovano con un clic.",
            "Si possono scegliere più download insieme (Ctrl+clic, Maiusc+clic, Ctrl+A) e ordinare l'elenco con un clic sul titolo di una colonna. Doppio clic apre il file, Spazio mette in pausa, Canc elimina.",
            "Impostazioni divise in sezioni, e limite di velocità a portata di mano nella barra in basso.",
        ],
        en: &[
            "Redesigned interface: the Add, Resume, Pause, Remove and Open folder buttons at the top; statuses and file types on the left; a table with size, progress, speed and time left in the middle; the details of the chosen download at the bottom.",
            "To download, just paste the link with Ctrl+V anywhere on the list, or press Add: if you have just copied a link, it is already filled in.",
            "Files that are not complete yet are easy to spot: they end in “.dropall” (for example “movie.mkv.dropall”) and get their real name only when they are whole. This applies to files and torrents; unfinished videos stay in the “Incomplete.dropall” folder.",
            "Videos and music can be paused and resumed from where they stopped, even after closing Dropall, and failed ones can be retried with a click.",
            "You can choose several downloads at once (Ctrl+click, Shift+click, Ctrl+A) and sort the list by clicking a column title. Double-click opens the file, Space pauses, Del removes.",
            "Settings split into sections, and the speed limit within reach in the bottom bar.",
        ],
    },
    Entry {
        version: "0.28.1",
        it: &[
            "Nuova barra del titolo nello stile del tuo sistema: Windows, macOS e, su Linux, KDE, GNOME, Cinnamon, XFCE e COSMIC. Segue il tema chiaro o scuro del sistema.",
            "Dalle impostazioni puoi scegliere lo stile della barra o tornare a quella nativa del sistema.",
        ],
        en: &[
            "New title bar in the style of your system: Windows, macOS and, on Linux, KDE, GNOME, Cinnamon, XFCE and COSMIC. It follows the system light or dark theme.",
            "In the settings you can pick the bar style or go back to the native system one.",
        ],
    },
    Entry {
        version: "0.28.0",
        it: &[
            "Strumenti in finestre separate: Anteprima, file di una pagina web, controllo del file e scelta dei file di un torrent si aprono in finestre di sistema a parte. Si può tornare alle finestre interne dalle impostazioni.",
            "Una finestrella sempre in primo piano mostra la velocità con il grafico (da attivare nelle impostazioni).",
            "Iscrizioni: aggiungi un canale o una playlist e Dropall scarica solo i video nuovi, all'avvio e ogni tot ore.",
            "Playlist: dall'anteprima scegli quali video scaricare.",
            "Sottotitoli (lingue a scelta, dentro il video o a parte), capitoli e cartelle automatiche per canale o per sito.",
            "Elenco: frecce, Pag su/giù, Inizio e Fine per muoversi con la tastiera.",
        ],
        en: &[
            "Tools in separate windows: Preview, files on a web page, file check and torrent file choice open in their own system windows. You can go back to inner windows in the settings.",
            "A small always-on-top window shows the speed with a graph (turn it on in the settings).",
            "Subscriptions: add a channel or playlist and Dropall downloads only the new videos, at startup and every few hours.",
            "Playlists: choose which videos to download from the preview.",
            "Subtitles (languages of your choice, inside the video or separate), chapters and automatic folders per channel or site.",
            "List: arrows, Page Up/Down, Home and End to move with the keyboard.",
        ],
    },
    Entry {
        version: "0.27.0",
        it: &[
            "Torrent: quando aggiungi un torrent o un magnet, Dropall mostra l'elenco dei file e scegli quali scaricare. Niente parte finché non confermi, e se chiudi la finestra puoi riaprirla dal pulsante «Scegli i file…». Si può disattivare nelle impostazioni.",
            "Spazio su disco: prima di scaricare un file Dropall controlla che ci sia posto e, se manca, lo dice chiaramente invece di fallire a metà.",
            "Link già presenti: se incolli un link che è già nell'elenco viene saltato, con un avviso.",
        ],
        en: &[
            "Torrents: when you add a torrent or magnet link, Dropall shows the list of files and you choose which to download. Nothing starts until you confirm, and if you close the window you can reopen it from the “Choose files…” button. It can be turned off in the settings.",
            "Disk space: before downloading a file Dropall checks there is room and, if not, says so clearly instead of failing halfway.",
            "Duplicate links: pasting a link that is already in the list skips it, with a notice.",
        ],
    },
    Entry {
        version: "0.26.1",
        it: &[
            "Aggiornamenti di Dropall: ora il programma ti avvisa quando c'è una nuova versione e decidi tu se installarla («Aggiorna ora», «Più tardi» o «Salta questa versione»). L'installazione automatica resta disponibile nelle impostazioni.",
            "Il controllo si ripete da solo ogni 6 ore e si può spegnere del tutto.",
        ],
        en: &[
            "Dropall updates: the app now tells you when a new version is out and you decide whether to install it (“Update now”, “Later” or “Skip this version”). Automatic installation is still available in the settings.",
            "The check repeats on its own every 6 hours and can be turned off completely.",
        ],
    },
    Entry {
        version: "0.26.0",
        it: &[
            "Più file insieme: nelle impostazioni scegli quanti file scaricare contemporaneamente (da 1 a 8).",
            "Quando aggiungi più file ti chiede se iniziare subito tutti insieme oppure solo il primo e mettere gli altri in coda. Puoi ricordare la scelta o cambiarla nelle impostazioni.",
            "L'elenco è diviso in gruppi: Sta scaricando, In coda, Finiti, Con errori. Ogni gruppo si apre e si chiude.",
        ],
        en: &[
            "Several files together: in the settings you choose how many files download at the same time (1 to 8).",
            "When you add several files it asks whether to start them all together or only the first one and queue the rest. You can remember the choice or change it in the settings.",
            "The list is split into groups: Downloading, Queued, Finished, With errors. Each group opens and closes.",
        ],
    },
    Entry {
        version: "0.25.0",
        it: &[
            "La cronologia dei video e della musica ora resta anche dopo aver chiuso Dropall.",
            "Riprova automatica: i download interrotti per la rete ripartono da soli (fino a 3 volte).",
            "Controllo SHA-256: dal menu «Altro» di un file scaricato puoi incollare l'impronta pubblicata dal sito e verificare che il file sia identico.",
            "Nelle impostazioni scegli come chiamare i file di video e musica (titolo, canale, data…).",
            "Se negli appunti c'è un link, quando torni su Dropall ti propone di aggiungerlo (da attivare nelle impostazioni).",
            "Limite di velocità a orari: una fascia (per esempio la notte) con un limite diverso.",
            "«Anteprima…»: titolo, durata e qualità di un video o di una playlist prima di scaricarlo.",
            "Esporta e importa le impostazioni da un file.",
            "Alto contrasto e animazioni ridotte, nelle impostazioni.",
            "Clic destro su un download dell'elenco: gli stessi comandi della scheda di dettaglio.",
        ],
        en: &[
            "The history of videos and music now stays after you close Dropall.",
            "Automatic retry: downloads interrupted by the network restart on their own (up to 3 times).",
            "SHA-256 check: from the “More” menu of a finished file you can paste the checksum published by the site and verify the file is identical.",
            "In the settings you choose how video and music files are named (title, channel, date…).",
            "If the clipboard holds a link, when you come back to Dropall it offers to add it (turn it on in the settings).",
            "Speed limit by time of day: a window (for example at night) with a different limit.",
            "“Preview…”: title, length and quality of a video or playlist before downloading it.",
            "Export and import the settings from a file.",
            "High contrast and reduced animations, in the settings.",
            "Right-click a download in the list: the same commands as the details panel.",
        ],
    },
    Entry {
        version: "0.24.3",
        it: &[
            "Per macOS c'è ora un'unica app universale: funziona sia sui Mac con chip Apple sia su quelli Intel.",
        ],
        en: &[
            "There is now a single universal app for macOS: it runs on both Apple Silicon and Intel Macs.",
        ],
    },
    Entry {
        version: "0.24.2",
        it: &[
            "Piccole correzioni all'interfaccia: il pannello dei dettagli non esce più dalla finestra quando un file usa molte connessioni.",
        ],
        en: &[
            "Minor UI fixes: the details panel no longer overflows the window when a file uses many connections.",
        ],
    },
    Entry {
        version: "0.24.1",
        it: &[
            "La barra laterale con le viste e il tipo di file ora si vede anche nelle finestre di media grandezza, e la finestra si apre un po' più larga.",
        ],
        en: &[
            "The sidebar with the views and the file type now also shows in medium-sized windows, and the window opens a little wider.",
        ],
    },
    Entry {
        version: "0.24.0",
        it: &[
            "Nuovo pulsante «Cancella cronologia…» sopra l'elenco: toglie tutti i download finiti o non riusciti, dopo una conferma. I file scaricati restano nella loro cartella.",
            "Nel riquadro «Sta scaricando» ora vedi velocità e tempo che manca di ogni download, e la velocità totale.",
            "Passando il mouse sull'icona nell'area di notifica vedi cosa sta scaricando, a che velocità e quanto manca (il popup è quello del sistema, solo testo).",
        ],
        en: &[
            "New “Clear history…” button above the list: it removes every finished or failed download, after a confirmation. Downloaded files stay in their folder.",
            "The “Downloading” panel now shows the speed and time left of each download, and the total speed.",
            "Hovering over the icon in the notification area shows what is downloading, at what speed and how long is left (the pop-up comes from the system, text only).",
        ],
    },
    Entry {
        version: "0.23.0",
        it: &[
            "Barra laterale più ordinata: il tipo di file (video e musica, documenti, compressi…) sta in una sezione chiusa sotto le viste, che mostra il tipo scelto e si apre con un clic.",
        ],
        en: &[
            "A tidier sidebar: the file type (video and music, documents, compressed…) is in a collapsed section under the views, showing the chosen type and opening with a click.",
        ],
    },
    Entry {
        version: "0.22.0",
        it: &[
            "Quando aggiungi dei file puoi scegliere quando partono: subito, stasera alle 22, oppure dopo che gli altri download sono finiti.",
            "Nell'elenco c'è la vista «In coda», e nel dettaglio di un file con più connessioni vedi l'avanzamento di ognuna.",
        ],
        en: &[
            "When you add files you can choose when they start: now, tonight at 10 pm, or after the other downloads have finished.",
            "The list has a “Queued” view, and the details of a file with several connections show the progress of each one.",
        ],
    },
    Entry {
        version: "0.21.0",
        it: &[
            "Nuovo aspetto «Sintesi» per l'elenco dei download: a sinistra le viste (Tutti, In corso, Completati, Con errori) e il tipo di file (video e musica, documenti, compressi, programmi, immagini, torrent), al centro un solo elenco con la ricerca, a destra i dettagli del download scelto.",
            "Nelle finestre strette le viste diventano una riga di pulsanti sopra l'elenco.",
        ],
        en: &[
            "New “Overview” look for the download list: on the left the views (All, In progress, Completed, With errors) and the file type (video and music, documents, compressed, programs, images, torrents), in the middle a single list with search, on the right the details of the selected download.",
            "On narrow windows the views become a row of buttons above the list.",
        ],
    },
    Entry {
        version: "0.20.0",
        it: &[
            "Barra dei comandi: premi Ctrl+K e scrivi cosa vuoi fare (pausa a tutti, riprendi, cerca, importa…). F1 mostra tutte le scorciatoie.",
            "Cerca nell'elenco dei download (Ctrl+F) e «File di una pagina web»: incolli l'indirizzo e scegli quali file scaricare.",
            "Importa ed esporta elenchi di link in un file di testo, e smista i file in cartelle per tipo (Video, Musica, Documenti…).",
            "Nuovi: proxy, avvio con il computer, modalità portatile, «Segnala un problema» e l'azione a fine download (chiudi, sospendi o spegni, con 20 secondi per annullare).",
        ],
        en: &[
            "Command bar: press Ctrl+K and type what you want to do (pause everything, resume, search, import…). F1 shows every shortcut.",
            "Search the download list (Ctrl+F) and “Files on a web page”: paste an address and choose which files to download.",
            "Import and export lists of links as a text file, and sort files into folders by type (Video, Music, Documents…).",
            "New: proxy, start with the computer, portable mode, “Report a problem” and an action when downloads finish (close, sleep or shut down, with 20 seconds to cancel).",
        ],
    },
    Entry {
        version: "0.19.0",
        it: &[
            "La pagina Scarica ora ti guida in tre passi: 1) incolla il link, 2) scegli cosa vuoi (solo la musica, il video o «Altro»), 3) scegli la cartella. Poi un solo pulsante grande.",
            "A destra vedi «Sta scaricando» con i primi download in corso, senza scorrere la lista.",
        ],
        en: &[
            "The Download page now guides you in three steps: 1) paste the link, 2) choose what you want (just the music, the video or “Something else”), 3) choose the folder. Then one big button.",
            "On the right, “Downloading” shows the first running downloads, so you do not have to scroll the list.",
        ],
    },
    Entry {
        version: "0.18.0",
        it: &["Nuovo aspetto dell'elenco download, «Bussola»: a sinistra la lista compatta, a destra il dettaglio del download scelto (stato, velocità, dimensione) con i suoi comandi. Si sceglie anche da tastiera."],
        en: &["New look for the download list, “Compass”: a compact list on the left and, on the right, the details of the selected download (status, speed, size) with its controls. It works from the keyboard too."],
    },
    Entry {
        version: "0.17.0",
        it: &["Puoi aggiungere nuove playlist e link di video mentre un altro elenco è in corso: restano «In coda» e partono da soli, uno dopo l'altro. Dalla riga in coda puoi toglierli."],
        en: &["You can add new playlists and video links while another list is running: they wait as “Queued” and start on their own, one after another. You can remove them from the queue."],
    },
    Entry {
        version: "0.16.0",
        it: &[
            "Tastiera: Ctrl+1…4 per cambiare pagina, Ctrl+Invio per scaricare. Cambiando pagina il focus va all'inizio della nuova pagina.",
            "Sotto il campo del link vedi sempre dove e come verrà scaricato (cartella, formato, limite), con «Cambia» per modificarlo al volo.",
        ],
        en: &[
            "Keyboard: Ctrl+1…4 to switch page, Ctrl+Enter to download. When you change page, focus moves to the start of the new page.",
            "Under the link box you always see where and how the download will go (folder, format, limit), with “Change” to adjust it on the spot.",
        ],
    },
    Entry {
        version: "0.15.0",
        it: &["Questa finestra: dopo ogni aggiornamento ti mostra le novità. Puoi riaprirla dal pulsante «Novità» in fondo alla pagina."],
        en: &["This window: after every update it shows you what's new. You can reopen it from the “What's new” button at the bottom of the page."],
    },
    Entry {
        version: "0.14.0",
        it: &[
            "Annunci per lo screen reader: Dropall dice quando un download finisce o non riesce, e se vuoi anche l'avanzamento al 25%, 50% e 75%. Si regola nelle Impostazioni.",
        ],
        en: &[
            "Screen reader announcements: Dropall says when a download finishes or fails, and, if you like, its progress at 25%, 50% and 75%. Set it in Settings.",
        ],
    },
    Entry {
        version: "0.13.1",
        it: &["I pulsanti di ogni riga dicono a quale download appartengono, e i titoli di pagina sono intestazioni per gli screen reader."],
        en: &["The buttons in every row say which download they belong to, and page titles are headings for screen readers."],
    },
    Entry {
        version: "0.13.0",
        it: &[
            "Più playlist insieme: incolla quanti link vuoi, ognuna va nella sua cartella.",
            "Tema arancio e nero.",
            "Gli avvisi di Windows ora mostrano nome e icona di Dropall.",
        ],
        en: &[
            "Several playlists at once: paste as many links as you like, each goes into its own folder.",
            "Orange and black theme.",
            "Windows notifications now show the Dropall name and icon.",
        ],
    },
    Entry {
        version: "0.12.0",
        it: &[
            "Nelle Impostazioni trovi cartelle, formato, bitrate (192 kbps), mp3rgain e limite di velocità predefiniti.",
            "Nella schermata Scarica puoi cambiarli solo per quel download.",
        ],
        en: &[
            "Settings now holds the default folders, format, bitrate (192 kbps), mp3rgain and speed limit.",
            "On the Download screen you can change them for that download only.",
        ],
    },
    Entry {
        version: "0.11.0",
        it: &["Nuovo aspetto: barra laterale con Scarica, Code, Torrent e Impostazioni, e una tabella con una riga per ogni download."],
        en: &["A new look: a sidebar with Download, Queues, Torrent and Settings, and a table with one row per download."],
    },
];

/// Quante versioni mostrare al massimo in una volta.
const MAX_ENTRIES: usize = 4;

fn parse(v: &str) -> Option<(u32, u32, u32)> {
    let mut p = v.trim().trim_start_matches('v').split('.');
    Some((
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
    ))
}

/// Le voci più nuove di `seen` (e non oltre `current`), al massimo `MAX_ENTRIES`.
/// Con `seen` vuoto o illeggibile mostra le ultime versioni.
pub(super) fn entries_since<'a>(entries: &'a [Entry], seen: &str, current: &str) -> Vec<&'a Entry> {
    let seen = parse(seen);
    let current = parse(current);
    entries
        .iter()
        .filter(|e| {
            let v = parse(e.version);
            v.is_some() && seen.is_none_or(|s| v > Some(s)) && current.is_none_or(|c| v <= Some(c))
        })
        .take(MAX_ENTRIES)
        .collect()
}

/// Va mostrata la finestra? Solo dopo un aggiornamento, a chi ha già accettato le avvertenze.
pub(super) fn due(seen: &str, current: &str, terms_accepted: bool) -> bool {
    terms_accepted && seen != current && !entries_since(ENTRIES, seen, current).is_empty()
}

impl App {
    pub(super) fn whatsnew_window(&mut self, ctx: &egui::Context) {
        if !self.show_news || !self.cfg.terms_accepted {
            return;
        }
        let list = entries_since(ENTRIES, &self.news_since, crate::selfupdate::CURRENT);
        let mut open = true;
        let mut dismissed = false;
        egui::Window::new(format!(
            "{} {}",
            tr!("Novità di Dropall", "What's new in Dropall"),
            crate::selfupdate::CURRENT
        ))
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .default_width(520.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.set_max_width(520.0);
            egui::ScrollArea::vertical()
                .max_height(340.0)
                .show(ui, |ui| {
                    for e in &list {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!("Dropall {}", e.version))
                                .strong()
                                .color(super::ACCENT_TEXT),
                        );
                        for line in tr!(e.it, e.en) {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("•");
                                ui.label(*line);
                            });
                        }
                    }
                });
            ui.add_space(10.0);
            let label = tr!("Ho capito", "Got it");
            let r = ui.add(
                egui::Button::new(RichText::new(label).strong().color(super::ON_ACCENT))
                    .fill(super::ACCENT)
                    .min_size(egui::vec2(160.0, 36.0)),
            );
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
            if r.clicked() {
                dismissed = true;
            }
        });
        if !open || dismissed {
            self.show_news = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn versions(v: Vec<&Entry>) -> Vec<&str> {
        v.iter().map(|e| e.version).collect()
    }

    #[test]
    fn shows_only_what_is_new_since_the_last_seen_version() {
        let l = entries_since(ENTRIES, "0.13.0", "0.14.0");
        assert_eq!(versions(l), ["0.14.0", "0.13.1"]);
    }

    #[test]
    fn first_time_shows_the_latest_few_and_never_more_than_the_cap() {
        let l = entries_since(ENTRIES, "", "0.28.1");
        assert_eq!(l.len(), MAX_ENTRIES.min(ENTRIES.len()));
        assert_eq!(l[0].version, "0.28.1");
    }

    #[test]
    fn due_only_after_an_update_for_people_who_accepted_the_terms() {
        assert!(due("0.13.0", "0.14.0", true));
        assert!(!due("0.28.1", "0.28.1", true));
        assert!(!due("0.13.0", "0.14.0", false));
        // una versione senza voci (per esempio una correzione) non apre nulla
        assert!(!due("0.28.1", "0.28.2", true));
    }

    #[test]
    fn every_entry_has_both_languages_and_a_valid_version() {
        for e in ENTRIES {
            assert!(parse(e.version).is_some());
            assert!(!e.it.is_empty() && e.it.len() == e.en.len());
        }
    }
}
