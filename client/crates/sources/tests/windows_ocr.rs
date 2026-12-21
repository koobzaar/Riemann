//! Windows OCR on every title of the recorded offers. Needs the pt-BR OCR language pack
//! (AGENTS.md, "Windows OCR"): a machine without it fails here, as the overlay would.
#![cfg(windows)]
#![forbid(unsafe_code)]

use riemann_sources::windows_ocr::{OcrError, OcrInitError, WindowsOcr};
use riemann_testdata::recorded_frame;
use riemann_vision::{ARENA, Frame, Layout, MAYHEM, Panel, Size, inspect, ocr_input};

fn titles(ocr: &WindowsOcr, name: &str) -> Vec<String> {
    let image = recorded_frame(&format!("mayhem_{name}.png"));
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, Size::new(2560, 1440), (328, 256))
        .expect("recorded card area");
    let Panel::Offer(offer) = inspect(&frame, MAYHEM) else { panic!("{name}: no offer") };
    offer.cards.iter().map(|card| ocr.read(&ocr_input(&card.title)).expect("read")).collect()
}

#[test]
fn arena_reads_the_recorded_anvil_and_numeric_description() {
    let ocr = WindowsOcr::new("pt-BR").expect("pt-BR OCR language pack installed");
    let image = recorded_frame("arena_prismatic_anvil.png");
    let frame =
        Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, Size::new(1920, 1080), (0, 0)).expect("frame");
    let Panel::Offer(offer) = inspect(&frame, ARENA) else { panic!("no item offer") };
    let read: Vec<_> = offer.cards.iter().map(|c| ocr.read(&ocr_input(&c.title)).expect("title")).collect();
    assert_eq!(read, ["Promessa Empírea", "Fenda Dimensional", "Manto da Noite Estrelada"]);
    let body = &offer.cards[1].details.as_ref().expect("details").description;
    let desc = ocr.read(&riemann_vision::small_text(body, 125, 2)).expect("stats");
    assert!(desc.contains("80") && desc.contains("40%") && desc.contains("300"), "{desc}");
}

#[test]
fn scoreboard_reads_all_team_health_values_and_the_next_match() {
    let ocr = WindowsOcr::new("pt-BR").expect("pt-BR OCR language pack installed");
    let image = recorded_frame("arena_prismatic_anvil.png");
    let frame =
        Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, Size::new(1920, 1080), (0, 0)).expect("frame");
    let hud = riemann_core::arena::hud::observe(&frame, &frame);
    let read = |title: &riemann_vision::Title| ocr.read(&riemann_vision::small_text(title, 125, 3)).expect("HUD");
    let scores: Vec<_> = hud.teams.iter().filter_map(|t| t.health.as_ref()).collect();
    let text = ocr.read(&riemann_vision::score_input(&scores).expect("scores")).expect("OCR");
    let rows: Vec<_> = hud.teams.iter().map(|t| (t.emblem, t.next, t.champions.clone())).collect();
    assert_eq!(hud.round.as_ref().map(read).as_deref(), Some("RODADA 2"));
    assert_eq!(hud.phase, riemann_core::arena::Phase::Preparation);
    assert_eq!(rows.len(), 6);
    assert_eq!(rows.iter().filter(|r| !r.2.is_empty()).count(), 2, "{rows:?}");
    assert_eq!(rows[1].2, ["jhin", "leona", "xinzhao"]);
    assert!(rows[3].1 && rows[3].0 == "sentinel");
    assert_eq!(rows[3].2, ["kaisa", "ashe", "tristana"]);
    assert_eq!(text, "100 100 100 85 85 85");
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
        ("two_lines", ["Caçada Noturna", "Arma do Destino", "Aprimorar Ápice da Tempestade"]),
    ];
    for (name, want) in expected {
        assert_eq!(titles(&ocr, name), want, "{name}");
    }
}

#[test]
fn a_title_over_two_lines_is_read_whole_at_both_sizes() {
    let ocr = WindowsOcr::new("pt-BR").expect("pt-BR OCR language pack installed");
    let expected = [
        ("mayhem_two_lines", (328, 256), MAYHEM, 2, "Aprimorar Ápice da Tempestade"),
        ("arena_gold", (592, 240), ARENA, 1, "Fragmento de Velocidade de Ataque"),
        ("arena_silver", (592, 240), ARENA, 1, "Fragmento de Aceleração de Habilidade"),
    ];
    for (name, (x, y), profiles, card, want) in expected {
        let full = recorded_frame(&format!("{name}.png"));
        let small = full.three_quarters();
        for (image, client, origin) in
            [(&full, Size::new(2560, 1440), (x, y)), (&small, Size::new(1920, 1080), (x / 4 * 3, y / 4 * 3))]
        {
            let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, origin).expect("frame");
            let Panel::Offer(offer) = inspect(&frame, profiles) else { panic!("{name}: no offer") };
            let read = ocr.read(&ocr_input(&offer.cards[card].title)).expect("read");
            // An accent lost at the smaller size still resolves.
            assert_eq!(read.replace('Á', "A"), want.replace('Á', "A"), "{client:?}");
        }
    }
}

/// Arena writes a heading over some names; the reader sees the pale ones.
#[test]
fn the_name_under_a_heading_is_read_with_it_or_alone() {
    let ocr = WindowsOcr::new("pt-BR").expect("pt-BR OCR language pack installed");
    let full = recorded_frame("arena_headings.png");
    let small = full.three_quarters();
    for (image, client, origin) in
        [(&full, Size::new(2560, 1440), (592, 240)), (&small, Size::new(1920, 1080), (444, 180))]
    {
        let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, origin).expect("frame");
        let Panel::Offer(offer) = inspect(&frame, ARENA) else { panic!("no offer") };
        // An accent lost at the smaller size still resolves.
        let read = |card: &riemann_vision::Card| ocr.read(&ocr_input(&card.title)).expect("read").replace('í', "i");
        let read: Vec<_> = offer.cards.iter().map(read).collect();
        assert_eq!(read, ["Vinculo Espiritual", "Agouro", "Grande Azar: Pacto Nefasto"], "{client:?}");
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

#[test]
fn the_arena_scoreboard_gives_champions_and_the_augment_hovered() {
    let ocr = WindowsOcr::new("pt-BR").expect("pt-BR OCR language pack installed");
    let full = recorded_frame("arena_board.png");
    let small = full.three_quarters();
    for (image, client, origin) in
        [(&full, Size::new(2560, 1440), (800, 412)), (&small, Size::new(1920, 1080), (600, 309))]
    {
        let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, origin).expect("frame");
        let board = riemann_core::arena::board::observe(&frame, None).expect("scoreboard");
        let expected = ["Skarner", "Riven", "Nocturne", "Nilah", "Nautilus", "Swain"];
        assert_eq!(board.rows.len(), expected.len());
        for (row, want) in board.rows.iter().zip(expected) {
            let read: Vec<_> = riemann_core::arena::board::champion_inputs(row)
                .map(|image| ocr.read(&image).expect("a reading"))
                .collect();
            assert!(read.iter().any(|name| name == want), "{client:?} {want}: {read:?}");
        }
    }
    for (name, want) in [("arena_board_tooltip.png", "Condutor Infernal"), ("arena_board_over_cards.png", "Fogo Baixo")]
    {
        let full = recorded_frame(name);
        let small = full.three_quarters();
        for (image, client, origin, cursor) in [
            (&full, Size::new(2560, 1440), (800, 412), (923, 608)),
            (&small, Size::new(1920, 1080), (600, 309), (692, 456)),
        ] {
            let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, origin).expect("frame");
            let board = riemann_core::arena::board::observe(&frame, Some(cursor)).expect("scoreboard");
            let (_, _, title) = board.hovered.expect("a tooltip");
            let read = ocr.read(&ocr_input(&title)).expect("a name");
            // One wrong letter still names one of the few augments that share the icon.
            let wrong = read.chars().zip(want.chars()).filter(|(a, b)| a != b).count();
            assert!(read.chars().count() == want.chars().count() && wrong <= 1, "{client:?} {want}: {read}");
        }
    }
}
