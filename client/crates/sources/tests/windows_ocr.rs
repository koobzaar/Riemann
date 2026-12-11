//! Windows OCR on every title of the recorded offers. Needs the pt-BR OCR language pack
//! (AGENTS.md, "Windows OCR"): a machine without it fails here, as the overlay would.
#![cfg(windows)]
#![forbid(unsafe_code)]

use riemann_sources::windows_ocr::{OcrError, OcrInitError, WindowsOcr};
use riemann_testdata::recorded_frame;
use riemann_vision::{Frame, Layout, MAYHEM, Panel, Size, inspect, ocr_input};

fn titles(ocr: &WindowsOcr, name: &str) -> Vec<String> {
    let image = recorded_frame(&format!("mayhem_{name}.png"));
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, Size::new(2560, 1440), (328, 256))
        .expect("recorded card area");
    let Panel::Offer(offer) = inspect(&frame, MAYHEM) else { panic!("{name}: no offer") };
    offer.cards.iter().map(|card| ocr.read(&ocr_input(&card.title)).expect("read")).collect()
}

#[test]
fn reads_every_settled_recorded_title_exactly() {
    let ocr = WindowsOcr::new("pt-BR").expect("pt-BR OCR language pack installed");
    let expected = [
        ("05-29", ["Sifão da Alma", "COBALTO CARMESIM", "Vulnerabilidade"]),
        ("08-48", ["O Boom e o Grave", "Raio Encolhedor", "Salvação"]),
        ("13-45", ["Axioma Arcano", "Inventor Apex", "Pão com Queijo"]),
        ("silver", ["Aprimorar Dança da Morte", "Aprimorar Coletora", "Mente Materializada"]),
        ("entrance_settled", ["Laceração Dourada", "Bola de Neve Sagrada", "Coragem do Colosso"]),
    ];
    for (name, want) in expected {
        assert_eq!(titles(&ocr, name), want, "{name}");
    }
}

#[test]
fn cards_read_at_the_same_time_each_get_their_title() {
    // One engine refuses a second read while one runs: the analysis reads every card at once.
    let ocr = WindowsOcr::new("pt-BR").expect("pt-BR OCR language pack installed");
    let image = recorded_frame("mayhem_13-45.png");
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, Size::new(2560, 1440), (328, 256))
        .expect("recorded card area");
    let Panel::Offer(offer) = inspect(&frame, MAYHEM) else { panic!("13-45: no offer") };
    let inputs: Vec<_> = offer.cards.iter().map(|card| ocr_input(&card.title)).collect();
    let start = std::sync::Barrier::new(inputs.len());
    let read: Vec<String> = std::thread::scope(|scope| {
        let (ocr, start) = (&ocr, &start);
        let jobs: Vec<_> = inputs
            .iter()
            .map(|input| {
                scope.spawn(move || {
                    start.wait();
                    ocr.read(input)
                })
            })
            .collect();
        jobs.into_iter().map(|job| job.join().expect("no panic").expect("read")).collect()
    });
    assert_eq!(read, ["Axioma Arcano", "Inventor Apex", "Pão com Queijo"]);
}

#[test]
fn a_missing_pack_falls_back_and_says_so_and_bad_input_is_refused() {
    assert!(matches!(WindowsOcr::new("xx-XX"), Err(OcrInitError::MissingLanguage(_))));
    assert!(matches!(WindowsOcr::with_fallback("pt_br"), Err(OcrInitError::InvalidLanguage(_))));
    let ocr = WindowsOcr::with_fallback("xx-XX").expect("some OCR language pack installed");
    assert!(ocr.fallback());
    assert!(!WindowsOcr::with_fallback("pt-br").expect("pt-BR OCR language pack installed").fallback(), "case");
    for (width, height) in [(0, 0), (0, 10), (10, 0), (100_000, 1)] {
        let image = riemann_vision::Gray::blank(width, height).expect("sized");
        assert!(matches!(ocr.read(&image), Err(OcrError::Size { .. })), "{width}x{height}");
    }
}
