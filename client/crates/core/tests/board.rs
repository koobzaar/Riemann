//! The recorded Arena scoreboard (Tab), at the size it was captured and at 1080p.
use riemann_core::arena::board::{self, names};
use riemann_testdata::{Image, recorded_frame};
use riemann_vision::{Frame, Layout, Size, board::Slot};

const QHD: Size = Size::new(2560, 1440);
const ORIGIN: (i32, i32) = (800, 412);

fn frame(image: &Image, client: Size, origin: (i32, i32)) -> Frame<'_> {
    Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, origin).expect("sized")
}

/// `best` candidate sets per row, as `id/id*stars`.
fn read(frame: &Frame<'_>) -> Vec<Vec<String>> {
    let board = board::observe(frame, None).expect("a scoreboard");
    board
        .rows
        .iter()
        .map(|row| {
            row.slots
                .iter()
                .map(|slot| match slot {
                    Slot::Empty => "-".to_owned(),
                    Slot::Unread => "?".to_owned(),
                    Slot::Seen { icons, stars } => {
                        let ids: Vec<_> = icons.iter().flat_map(|i| names(*i)).cloned().collect();
                        format!("{}*{}", ids.join("/"), stars.unwrap_or(0))
                    }
                })
                .collect()
        })
        .collect()
}

#[test]
fn every_augment_and_level_is_read_at_both_sizes() {
    let image = recorded_frame("arena_board.png");
    let small = image.three_quarters();
    let expected = [
        [
            "tank_engine*2",
            "gamba_anvil/quest_rite_of_the_forge_god/thief_s_gloves*0",
            "spirit_link*3",
            "heavy_hitter/light_em_up*1",
        ],
        ["with_haste*1", "dashing*2", "final_form/surge_field*2", "trailblazer*1"],
        ["twice_thrice*2", "double_tap/dual_wield*3", "tap_dancer*1", "heavy_hitter/light_em_up*2"],
        [
            "nesting_doll*3",
            "contract_killer*2",
            "erosion/hextech_soul/infernal_soul*1",
            "adapt/escapade/upgrade_collector*1",
        ],
        ["stats_on_stats*1", "slow_cooker*3", "buff_buddies*1", "clothesline*1"],
        ["tank_engine*2", "goliath*3", "infernal_conduit*2", "-"],
    ];
    for frame in [frame(&image, QHD, ORIGIN), frame(&small, Size::new(1920, 1080), (600, 309))] {
        assert!(riemann_vision::board::probe(&frame));
        let rows = read(&frame);
        assert_eq!(rows.len(), 6);
        for (row, want) in rows.iter().zip(expected) {
            assert_eq!(row[..4], want, "{rows:#?}");
            assert_eq!(row[4..], ["-", "-"]);
        }
        let own: Vec<bool> = board::observe(&frame, None).expect("board").rows.iter().map(|r| r.own).collect();
        assert_eq!(own, [true, false, false, false, false, false]);
    }
}

#[test]
fn a_tooltip_hides_rows_instead_of_changing_them_and_names_the_slot_under_the_cursor() {
    let clean = read(&frame(&recorded_frame("arena_board.png"), QHD, ORIGIN));
    for name in ["arena_board_tooltip.png", "arena_board_over_cards.png"] {
        let image = recorded_frame(name);
        let frame = frame(&image, QHD, ORIGIN);
        assert!(riemann_vision::board::probe(&frame), "{name}");
        let rows = read(&frame);
        assert!((2..6).contains(&rows.len()), "{name}: {}", rows.len());
        assert!(rows.iter().all(|row| clean.contains(row)), "{name}: {rows:#?}");
        // The fourth slot of the first row.
        let hovered = board::observe(&frame, Some((923, 608))).expect("board").hovered.expect("a tooltip");
        assert_eq!((hovered.0, hovered.1), (0, 3));
        assert!(board::observe(&frame, Some((100, 100))).expect("board").hovered.is_none());
    }
    let image = recorded_frame("arena_board.png");
    let frame = self::frame(&image, QHD, ORIGIN);
    assert!(board::observe(&frame, Some((923, 608))).expect("board").hovered.is_none(), "no tooltip is up");
}

#[test]
fn the_arena_without_the_scoreboard_is_not_one() {
    let image = recorded_frame("arena_prismatic_anvil.png");
    let frame = frame(&image, Size::new(1920, 1080), (0, 0));
    assert!(!riemann_vision::board::probe(&frame));
    assert!(board::observe(&frame, None).is_none());
}

#[test]
fn an_open_shop_is_not_a_scoreboard_with_nothing_picked() {
    // The empty side of the shop is as flat and nearly as dark as the panel of the scoreboard.
    let (width, height) = (960, 852);
    let image = Image { width, height, rgb: [10, 27, 39].repeat(width * height) };
    let frame = frame(&image, QHD, ORIGIN);
    assert!(!riemann_vision::board::probe(&frame));
    assert!(board::observe(&frame, None).is_none());
}

#[test]
fn no_opponent_is_taken_for_the_player_when_dead_or_under_the_cursor() {
    let red_of_the_dead = ([235, 10, 10], Some(0));
    let gold_of_the_cursor = ([224, 178, 66], None);
    for (color, own) in [red_of_the_dead, gold_of_the_cursor] {
        let mut image = recorded_frame("arena_board.png");
        // Where the first opponent's name is.
        for y in 6..20 {
            for x in (640..760).step_by(3) {
                let at = (y * image.width + x) * 3;
                image.rgb[at..at + 3].copy_from_slice(&color);
            }
        }
        let board = board::observe(&frame(&image, QHD, ORIGIN), None).expect("board");
        assert_eq!(board.rows.iter().position(|row| row.own), own);
    }
}
