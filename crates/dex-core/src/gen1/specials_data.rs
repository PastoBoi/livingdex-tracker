// GENERATED from pret/pokered and pret/pokeyellow (map objects, scripts,
// data/events). Do not edit by hand. Static battles, gifts, fossils, Game
// Corner prizes and in-game trades (dex = the Pokémon you receive).

use super::encounters::{e, Encounter, Method::*};

pub(super) static RED: &[(u8, &[Encounter])] = &[
    (23, &[e(Static, 143, 30, 30, 0)]),
    (27, &[e(Static, 143, 30, 30, 0)]),
    (
        40,
        &[
            e(Gift, 1, 5, 5, 0),
            e(Gift, 4, 5, 5, 0),
            e(Gift, 7, 5, 5, 0),
        ],
    ),
    (48, &[e(Trade, 122, 0, 0, 0)]),
    (63, &[e(Trade, 124, 0, 0, 0)]),
    (68, &[e(Gift, 129, 5, 5, 0)]),
    (71, &[e(Trade, 29, 0, 0, 0)]),
    (
        83,
        &[
            e(Static, 100, 40, 40, 0),
            e(Static, 101, 43, 43, 0),
            e(Static, 145, 50, 50, 0),
        ],
    ),
    (86, &[e(Trade, 30, 0, 0, 0)]),
    (132, &[e(Gift, 133, 25, 25, 0)]),
    (
        137,
        &[
            e(Prize, 63, 9, 9, 0),
            e(Prize, 35, 8, 8, 0),
            e(Prize, 30, 17, 17, 0),
            e(Prize, 147, 18, 18, 0),
            e(Prize, 123, 25, 25, 0),
            e(Prize, 137, 26, 26, 0),
        ],
    ),
    (162, &[e(Static, 144, 50, 50, 0)]),
    (168, &[e(Trade, 101, 0, 0, 0), e(Trade, 114, 0, 0, 0)]),
    (
        170,
        &[
            e(Gift, 138, 30, 30, 0),
            e(Gift, 140, 30, 30, 0),
            e(Gift, 142, 30, 30, 0),
            e(Trade, 86, 0, 0, 0),
        ],
    ),
    (177, &[e(Gift, 106, 30, 30, 0), e(Gift, 107, 30, 30, 0)]),
    (191, &[e(Trade, 108, 0, 0, 0)]),
    (194, &[e(Static, 146, 50, 50, 0)]),
    (196, &[e(Trade, 83, 0, 0, 0)]),
    (212, &[e(Gift, 131, 15, 15, 0)]),
    (227, &[e(Static, 150, 70, 70, 0)]),
];
pub(super) static BLUE: &[(u8, &[Encounter])] = &[
    (23, &[e(Static, 143, 30, 30, 0)]),
    (27, &[e(Static, 143, 30, 30, 0)]),
    (
        40,
        &[
            e(Gift, 1, 5, 5, 0),
            e(Gift, 4, 5, 5, 0),
            e(Gift, 7, 5, 5, 0),
        ],
    ),
    (48, &[e(Trade, 122, 0, 0, 0)]),
    (63, &[e(Trade, 124, 0, 0, 0)]),
    (68, &[e(Gift, 129, 5, 5, 0)]),
    (71, &[e(Trade, 29, 0, 0, 0)]),
    (
        83,
        &[
            e(Static, 100, 40, 40, 0),
            e(Static, 101, 43, 43, 0),
            e(Static, 145, 50, 50, 0),
        ],
    ),
    (86, &[e(Trade, 30, 0, 0, 0)]),
    (132, &[e(Gift, 133, 25, 25, 0)]),
    (
        137,
        &[
            e(Prize, 63, 6, 6, 0),
            e(Prize, 35, 12, 12, 0),
            e(Prize, 33, 17, 17, 0),
            e(Prize, 127, 20, 20, 0),
            e(Prize, 147, 24, 24, 0),
            e(Prize, 137, 18, 18, 0),
        ],
    ),
    (162, &[e(Static, 144, 50, 50, 0)]),
    (168, &[e(Trade, 101, 0, 0, 0), e(Trade, 114, 0, 0, 0)]),
    (
        170,
        &[
            e(Gift, 138, 30, 30, 0),
            e(Gift, 140, 30, 30, 0),
            e(Gift, 142, 30, 30, 0),
            e(Trade, 86, 0, 0, 0),
        ],
    ),
    (177, &[e(Gift, 106, 30, 30, 0), e(Gift, 107, 30, 30, 0)]),
    (191, &[e(Trade, 108, 0, 0, 0)]),
    (194, &[e(Static, 146, 50, 50, 0)]),
    (196, &[e(Trade, 83, 0, 0, 0)]),
    (212, &[e(Gift, 131, 15, 15, 0)]),
    (227, &[e(Static, 150, 70, 70, 0)]),
];
pub(super) static YELLOW: &[(u8, &[Encounter])] = &[
    (5, &[e(Gift, 7, 10, 10, 0)]),
    (23, &[e(Static, 143, 30, 30, 0)]),
    (27, &[e(Static, 143, 30, 30, 0)]),
    (35, &[e(Gift, 4, 10, 10, 0)]),
    (40, &[e(Gift, 25, 5, 5, 0)]),
    (48, &[e(Trade, 122, 0, 0, 0)]),
    (63, &[e(Gift, 1, 10, 10, 0)]),
    (68, &[e(Gift, 129, 5, 5, 0)]),
    (71, &[e(Trade, 67, 0, 0, 0)]),
    (
        83,
        &[
            e(Static, 100, 40, 40, 0),
            e(Static, 101, 43, 43, 0),
            e(Static, 145, 50, 50, 0),
        ],
    ),
    (86, &[e(Trade, 51, 0, 0, 0)]),
    (132, &[e(Gift, 133, 25, 25, 0)]),
    (
        137,
        &[
            e(Prize, 63, 15, 15, 0),
            e(Prize, 37, 18, 18, 0),
            e(Prize, 40, 22, 22, 0),
            e(Prize, 123, 30, 30, 0),
            e(Prize, 127, 30, 30, 0),
            e(Prize, 137, 26, 26, 0),
        ],
    ),
    (162, &[e(Static, 144, 50, 50, 0)]),
    (168, &[e(Trade, 112, 0, 0, 0), e(Trade, 87, 0, 0, 0)]),
    (
        170,
        &[
            e(Gift, 138, 30, 30, 0),
            e(Gift, 140, 30, 30, 0),
            e(Gift, 142, 30, 30, 0),
            e(Trade, 89, 0, 0, 0),
        ],
    ),
    (177, &[e(Gift, 106, 30, 30, 0), e(Gift, 107, 30, 30, 0)]),
    (191, &[e(Trade, 47, 0, 0, 0)]),
    (194, &[e(Static, 146, 50, 50, 0)]),
    (212, &[e(Gift, 131, 15, 15, 0)]),
    (227, &[e(Static, 150, 70, 70, 0)]),
];
