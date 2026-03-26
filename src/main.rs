#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::gpio::{Input, Pull};
use embassy_rp::peripherals::{PIN_2, PIN_3, PIN_4, PIN_5, PIN_6, PIN_10, PIN_11, PIN_12, PIN_13};
use embassy_rp::spi::{self, Spi};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embassy_time::{Duration, Timer};
use panic_halt as _;

// ─── Types d'événements inter-tâches ────────────────────────────────────────

/// Événements envoyés par input_task → sequencer_task
#[derive(Clone, Copy, Debug)]
pub enum ButtonEvent {
    Pressed(u8),   // index du bouton (0..N)
    Released(u8),
}

/// Événements envoyés par sequencer_task → audio_task
#[derive(Clone, Copy, Debug)]
pub enum NoteEvent {
    NoteOn  { channel: u8, note: u8, velocity: u8 },
    NoteOff { channel: u8, note: u8 },
}

// ─── Canaux inter-tâches (statiques, zéro allocation) ───────────────────────

/// input_task → sequencer_task
static BUTTON_CHANNEL: Channel<CriticalSectionRawMutex, ButtonEvent, 8> = Channel::new();

/// sequencer_task → audio_task
static NOTE_CHANNEL: Channel<CriticalSectionRawMutex, NoteEvent, 8> = Channel::new();

// ─── Entry point Embassy ────────────────────────────────────────────────────

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    // Initialise tous les périphériques RP2350
    let p = embassy_rp::init(Default::default());

    // Spawn des 4 tâches — l'ordre n'a pas d'importance, Embassy gère les priorités
    spawner.spawn(audio_task()).unwrap();
    spawner.spawn(sequencer_task()).unwrap();
    spawner.spawn(ui_task()).unwrap();
    spawner.spawn(input_task()).unwrap();
}

// ─── audio_task ─────────────────────────────────────────────────────────────
// Priorité maximale. Remplit le buffer DMA I2S à 44 100 Hz.
// Ne bloque JAMAIS, n'alloue JAMAIS, ne touche pas l'écran.

#[embassy_executor::task]
async fn audio_task() {
    // TODO: initialiser I2S vers PCM5102 via embassy_rp::pio ou i2s driver
    // TODO: configurer DMA double-buffer (ping-pong) pour le flux audio
    // TODO: instancier le Mixer et les oscillateurs

    loop {
        // Récupère les NoteEvent en attente sans bloquer (try_receive)
        while let Ok(event) = NOTE_CHANNEL.try_receive() {
            match event {
                NoteEvent::NoteOn { channel, note, velocity } => {
                    // TODO: activer la voix correspondante dans le Mixer
                    let _ = (channel, note, velocity);
                }
                NoteEvent::NoteOff { channel, note } => {
                    // TODO: déclencher la phase Release de l'enveloppe ADSR
                    let _ = (channel, note);
                }
            }
        }

        // TODO: synthétiser le prochain buffer audio et l'envoyer via DMA
        // Timer de placeholder — sera remplacé par l'attente DMA réelle
        Timer::after(Duration::from_micros(362)).await; // ~1 buffer @ 44100Hz / 16 samples
    }
}

// ─── sequencer_task ─────────────────────────────────────────────────────────
// Gère le BPM, parcourt les patterns, envoie des NoteEvent à audio_task.

#[embassy_executor::task]
async fn sequencer_task() {
    // TODO: instancier Pattern, Song, Clock

    const BPM: u64 = 120;
    // Durée d'un pas (16e de mesure) en ms : 60_000 / (BPM * 4)
    let step_duration = Duration::from_millis(60_000 / (BPM * 4));

    let mut step: u8 = 0;

    loop {
        // TODO: lire le pattern courant à la position `step`
        // TODO: envoyer NoteOn / NoteOff selon les données du pattern
        // Exemple squelette :
        // if pattern.has_note(step) {
        //     let note = pattern.get_note(step);
        //     NOTE_CHANNEL.send(NoteEvent::NoteOn { channel: 0, note, velocity: 100 }).await;
        // }

        // Traite les ButtonEvent reçus depuis input_task
        while let Ok(event) = BUTTON_CHANNEL.try_receive() {
            match event {
                ButtonEvent::Pressed(idx) => {
                    // TODO: modifier le pattern, changer de vue, etc.
                    let _ = idx;
                }
                ButtonEvent::Released(idx) => {
                    let _ = idx;
                }
            }
        }

        step = (step + 1) % 16;
        Timer::after(step_duration).await;
    }
}

// ─── ui_task ────────────────────────────────────────────────────────────────
// Rafraîchit l'écran ILI9341 via SPI. Lit l'état, ne le modifie pas.

#[embassy_executor::task]
async fn ui_task() {
    // TODO: initialiser SPI + ILI9341 via mipidsi
    // TODO: instancier les vues (PatternView, SongView)

    loop {
        // TODO: lire l'état global (pattern courant, curseur, BPM)
        // TODO: render la vue active vers le framebuffer
        // TODO: flush le framebuffer vers l'écran

        // ~30 FPS — l'UI n'a pas besoin d'être plus rapide
        Timer::after(Duration::from_millis(33)).await;
    }
}

// ─── input_task ─────────────────────────────────────────────────────────────
// Lit les boutons GPIO avec debounce async, envoie des ButtonEvent.

#[embassy_executor::task]
async fn input_task() {
    // TODO: initialiser les GPIO en Input avec pull-up interne
    // TODO: implémenter le debounce (attendre ~5ms de stabilité)

    loop {
        // TODO: détecter les fronts montants/descendants sur chaque bouton
        // TODO: BUTTON_CHANNEL.send(ButtonEvent::Pressed(idx)).await;

        // Polling toutes les 5ms — assez fin pour un debounce correct
        Timer::after(Duration::from_millis(5)).await;
    }
}