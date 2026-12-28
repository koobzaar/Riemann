//! What a reader is given for every settled recorded title, as clients of other sizes and shapes
//! would show it, and on Windows how its OCR reads each one. The recordings are of 2560 × 1440:
//! the other sizes are resized from them, which is not what the game would draw, so this tells how
//! the reading holds as a title gets smaller, and only a frame of the game tells the rest.
//!
//! `cargo run -p riemann-sources --example read_sizes [-- <folder>]`. With a folder, the images
//! are written there as PGM files, for another reader to try. Needs the pt-BR OCR language pack.

#![forbid(unsafe_code)]

use std::{error::Error, fs, path::Path};

use riemann_testdata::recorded_frame;
use riemann_vision::{Frame, Gray, Layout, MAYHEM, Panel, Size, card_region, inspect, ocr_input};

/// The frames of `crates/testdata/recorded` whose titles are settled, and what they say.
const SETTLED: [(&str, [&str; 3]); 7] = [
    ("05-29", ["Sifão da Alma", "COBALTO CARMESIM", "Vulnerabilidade"]),
    ("08-48", ["O Boom e o Grave", "Raio Encolhedor", "Salvação"]),
    ("13-45", ["Axioma Arcano", "Inventor Apex", "Pão com Queijo"]),
    ("silver", ["Aprimorar Dança da Morte", "Aprimorar Coletora", "Mente Materializada"]),
    ("entrance_settled", ["Laceração Dourada", "Bola de Neve Sagrada", "Coragem do Colosso"]),
    ("two_lines", ["Caçada Noturna", "Arma do Destino", "Aprimorar Ápice da Tempestade"]),
    ("sweep_settled", ["Iluminando!", "Forjado pelo Mestre", "Uén Uón Uén Uón"]),
];

/// The two sizes measured, then smaller, larger and of other shapes.
const CLIENTS: [(u32, u32); 10] = [
    (2560, 1440),
    (1920, 1080),
    (1600, 900),
    (1366, 768),
    (1280, 720),
    (1024, 768),
    (1280, 1024),
    (1920, 1200),
    (3440, 1440),
    (3840, 2160),
];

type Read = Result<String, Box<dyn Error>>;

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args().nth(1);
    if let Some(folder) = &folder {
        fs::create_dir_all(folder)?;
    }
    let reader = reader()?;
    for (width, height) in CLIENTS {
        let (mut images, mut misread) = (0, Vec::new());
        for (name, titles) in SETTLED {
            let shown = reader_images(name, Size::new(width, height))?;
            for (card, (image, title)) in shown.iter().zip(titles).enumerate() {
                images += 1;
                if let Some(folder) = &folder {
                    let file = format!("{name}_{width}x{height}_{card}.pgm");
                    write(&Path::new(folder).join(file), image)?;
                }
                if let Some(read) = &reader {
                    let read = read(image)?;
                    if read != title {
                        misread.push((title, read));
                    }
                }
            }
        }
        match &reader {
            Some(_) => println!("{width} x {height}: {} of {images} read exactly", images - misread.len()),
            None => println!("{width} x {height}: {images} images, and no reader on this system"),
        }
        for (title, read) in misread {
            println!("    {title:?} read {read:?}");
        }
    }
    Ok(())
}

/// What the reader gets for each card of a recorded Mayhem offer, in a client of `client`.
fn reader_images(name: &str, client: Size) -> Result<Vec<Gray>, Box<dyn Error>> {
    let cards = card_region(MAYHEM, client).ok_or("Mayhem has cards")?;
    let (width, height) = (usize::try_from(cards.width())?, usize::try_from(cards.height())?);
    let image = recorded_frame(&format!("mayhem_{name}.png")).resized(width, height);
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, (cards.left, cards.top))?;
    match inspect(&frame, MAYHEM) {
        Panel::Offer(offer) => Ok(offer.cards.iter().map(|card| ocr_input(&card.title)).collect()),
        other => Err(format!("{name} at {client:?} shows no offer: {other:?}").into()),
    }
}

fn write(path: &Path, image: &Gray) -> Result<(), Box<dyn Error>> {
    let mut file = format!("P5\n{} {}\n255\n", image.width(), image.height()).into_bytes();
    file.extend_from_slice(image.pixels());
    Ok(fs::write(path, file)?)
}

/// The reader of this system: Windows OCR. Elsewhere there is none, and the images are still made.
#[cfg(windows)]
fn reader() -> Result<Option<impl Fn(&Gray) -> Read>, Box<dyn Error>> {
    let ocr = riemann_sources::windows_ocr::WindowsOcr::new("pt-BR")?;
    Ok(Some(move |image: &Gray| -> Read { Ok(ocr.read(image)?) }))
}

#[cfg(not(windows))]
fn reader() -> Result<Option<fn(&Gray) -> Read>, Box<dyn Error>> {
    Ok(None)
}
