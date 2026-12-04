//! Gen 1 (Red / Blue) wild encounters and map names, per map id.
//!
//! GENERATED from the pret/pokered disassembly (data/wild, data/wild/super_rod.asm,
//! constants/map_constants.asm) by a one-off script; do not edit by hand.
//! Species are national dex numbers; `chance` is the percentage of encounters of
//! that method on that map (fishing: share of the rod's table).
//! Map names are in Spanish because they are shown to the user as-is.

use super::encounters::{e, Encounter, Method::*};

pub(super) const MAP_COUNT: usize = 248;

pub(super) static MAP_NAMES: [&str; MAP_COUNT] = [
    "Pueblo Paleta",                       // $00 PALLET_TOWN
    "Ciudad Verde",                        // $01 VIRIDIAN_CITY
    "Ciudad Plateada",                     // $02 PEWTER_CITY
    "Ciudad Celeste",                      // $03 CERULEAN_CITY
    "Pueblo Lavanda",                      // $04 LAVENDER_TOWN
    "Ciudad Carmín",                       // $05 VERMILION_CITY
    "Ciudad Azulona",                      // $06 CELADON_CITY
    "Ciudad Fucsia",                       // $07 FUCHSIA_CITY
    "Isla Canela",                         // $08 CINNABAR_ISLAND
    "Meseta Añil",                         // $09 INDIGO_PLATEAU
    "Ciudad Azafrán",                      // $0A SAFFRON_CITY
    "",                                    // $0B UNUSED_MAP_0B
    "Ruta 1",                              // $0C ROUTE_1
    "Ruta 2",                              // $0D ROUTE_2
    "Ruta 3",                              // $0E ROUTE_3
    "Ruta 4",                              // $0F ROUTE_4
    "Ruta 5",                              // $10 ROUTE_5
    "Ruta 6",                              // $11 ROUTE_6
    "Ruta 7",                              // $12 ROUTE_7
    "Ruta 8",                              // $13 ROUTE_8
    "Ruta 9",                              // $14 ROUTE_9
    "Ruta 10",                             // $15 ROUTE_10
    "Ruta 11",                             // $16 ROUTE_11
    "Ruta 12",                             // $17 ROUTE_12
    "Ruta 13",                             // $18 ROUTE_13
    "Ruta 14",                             // $19 ROUTE_14
    "Ruta 15",                             // $1A ROUTE_15
    "Ruta 16",                             // $1B ROUTE_16
    "Ruta 17",                             // $1C ROUTE_17
    "Ruta 18",                             // $1D ROUTE_18
    "Ruta 19",                             // $1E ROUTE_19
    "Ruta 20",                             // $1F ROUTE_20
    "Ruta 21",                             // $20 ROUTE_21
    "Ruta 22",                             // $21 ROUTE_22
    "Ruta 23",                             // $22 ROUTE_23
    "Ruta 24",                             // $23 ROUTE_24
    "Ruta 25",                             // $24 ROUTE_25
    "Casa de Rojo · piso 1",               // $25 REDS_HOUSE_1F
    "Casa de Rojo · piso 2",               // $26 REDS_HOUSE_2F
    "Casa de Azul",                        // $27 BLUES_HOUSE
    "Laboratorio del Prof. Oak",           // $28 OAKS_LAB
    "Centro Pokémon de Ciudad Verde",      // $29 VIRIDIAN_POKECENTER
    "Tienda de Ciudad Verde",              // $2A VIRIDIAN_MART
    "Ciudad Verde (casa)",                 // $2B VIRIDIAN_SCHOOL_HOUSE
    "Ciudad Verde (casa)",                 // $2C VIRIDIAN_NICKNAME_HOUSE
    "Gimnasio de Ciudad Verde",            // $2D VIRIDIAN_GYM
    "Cueva Diglett (entrada Ruta 2)",      // $2E DIGLETTS_CAVE_ROUTE_2
    "Bosque Verde (garita norte)",         // $2F VIRIDIAN_FOREST_NORTH_GATE
    "Ruta 2 (casa)",                       // $30 ROUTE_2_TRADE_HOUSE
    "Ruta 2 (garita)",                     // $31 ROUTE_2_GATE
    "Bosque Verde (garita sur)",           // $32 VIRIDIAN_FOREST_SOUTH_GATE
    "Bosque Verde",                        // $33 VIRIDIAN_FOREST
    "Museo de Ciencias · piso 1",          // $34 MUSEUM_1F
    "Museo de Ciencias · piso 2",          // $35 MUSEUM_2F
    "Gimnasio de Ciudad Plateada",         // $36 PEWTER_GYM
    "Ciudad Plateada (casa)",              // $37 PEWTER_NIDORAN_HOUSE
    "Tienda de Ciudad Plateada",           // $38 PEWTER_MART
    "Ciudad Plateada (casa)",              // $39 PEWTER_SPEECH_HOUSE
    "Centro Pokémon de Ciudad Plateada",   // $3A PEWTER_POKECENTER
    "Mt. Moon · piso 1",                   // $3B MT_MOON_1F
    "Mt. Moon · sótano 1",                 // $3C MT_MOON_B1F
    "Mt. Moon · sótano 2",                 // $3D MT_MOON_B2F
    "Ciudad Celeste (casa)",               // $3E CERULEAN_TRASHED_HOUSE
    "Ciudad Celeste (casa)",               // $3F CERULEAN_TRADE_HOUSE
    "Centro Pokémon de Ciudad Celeste",    // $40 CERULEAN_POKECENTER
    "Gimnasio de Ciudad Celeste",          // $41 CERULEAN_GYM
    "Tienda de bicis",                     // $42 BIKE_SHOP
    "Tienda de Ciudad Celeste",            // $43 CERULEAN_MART
    "Centro Pokémon de Mt. Moon",          // $44 MT_MOON_POKECENTER
    "Ciudad Celeste (casa)",               // $45 CERULEAN_TRASHED_HOUSE_COPY
    "Ruta 5 (garita)",                     // $46 ROUTE_5_GATE
    "Camino subterráneo",                  // $47 UNDERGROUND_PATH_ROUTE_5
    "Guardería",                           // $48 DAYCARE
    "Ruta 6 (garita)",                     // $49 ROUTE_6_GATE
    "Camino subterráneo",                  // $4A UNDERGROUND_PATH_ROUTE_6
    "Camino subterráneo",                  // $4B UNDERGROUND_PATH_ROUTE_6_COPY
    "Ruta 7 (garita)",                     // $4C ROUTE_7_GATE
    "Camino subterráneo",                  // $4D UNDERGROUND_PATH_ROUTE_7
    "Camino subterráneo",                  // $4E UNDERGROUND_PATH_ROUTE_7_COPY
    "Ruta 8 (garita)",                     // $4F ROUTE_8_GATE
    "Camino subterráneo",                  // $50 UNDERGROUND_PATH_ROUTE_8
    "Centro Pokémon del Túnel Roca",       // $51 ROCK_TUNNEL_POKECENTER
    "Túnel Roca · piso 1",                 // $52 ROCK_TUNNEL_1F
    "Central Energía",                     // $53 POWER_PLANT
    "Ruta 11 (garita) · piso 1",           // $54 ROUTE_11_GATE_1F
    "Cueva Diglett (entrada Ruta 11)",     // $55 DIGLETTS_CAVE_ROUTE_11
    "Ruta 11 (garita) · piso 2",           // $56 ROUTE_11_GATE_2F
    "Ruta 12 (garita) · piso 1",           // $57 ROUTE_12_GATE_1F
    "Casa de Bill",                        // $58 BILLS_HOUSE
    "Centro Pokémon de Ciudad Carmín",     // $59 VERMILION_POKECENTER
    "Club de Fans de Pokémon",             // $5A POKEMON_FAN_CLUB
    "Tienda de Ciudad Carmín",             // $5B VERMILION_MART
    "Gimnasio de Ciudad Carmín",           // $5C VERMILION_GYM
    "Ciudad Carmín (casa)",                // $5D VERMILION_PIDGEY_HOUSE
    "Muelle de Ciudad Carmín",             // $5E VERMILION_DOCK
    "S.S. Anne · piso 1",                  // $5F SS_ANNE_1F
    "S.S. Anne · piso 2",                  // $60 SS_ANNE_2F
    "S.S. Anne · piso 3",                  // $61 SS_ANNE_3F
    "S.S. Anne · sótano 1",                // $62 SS_ANNE_B1F
    "S.S. Anne",                           // $63 SS_ANNE_BOW
    "S.S. Anne",                           // $64 SS_ANNE_KITCHEN
    "S.S. Anne",                           // $65 SS_ANNE_CAPTAINS_ROOM
    "S.S. Anne",                           // $66 SS_ANNE_1F_ROOMS
    "S.S. Anne",                           // $67 SS_ANNE_2F_ROOMS
    "S.S. Anne",                           // $68 SS_ANNE_B1F_ROOMS
    "",                                    // $69 UNUSED_MAP_69
    "",                                    // $6A UNUSED_MAP_6A
    "",                                    // $6B UNUSED_MAP_6B
    "Calle Victoria · piso 1",             // $6C VICTORY_ROAD_1F
    "",                                    // $6D UNUSED_MAP_6D
    "",                                    // $6E UNUSED_MAP_6E
    "",                                    // $6F UNUSED_MAP_6F
    "",                                    // $70 UNUSED_MAP_70
    "Alto Mando: Lance",                   // $71 LANCES_ROOM
    "",                                    // $72 UNUSED_MAP_72
    "",                                    // $73 UNUSED_MAP_73
    "",                                    // $74 UNUSED_MAP_74
    "",                                    // $75 UNUSED_MAP_75
    "Hall de la Fama",                     // $76 HALL_OF_FAME
    "Camino subterráneo",                  // $77 UNDERGROUND_PATH_NORTH_SOUTH
    "Sala del Campeón",                    // $78 CHAMPIONS_ROOM
    "Camino subterráneo",                  // $79 UNDERGROUND_PATH_WEST_EAST
    "Centro Comercial Azulona · piso 1",   // $7A CELADON_MART_1F
    "Centro Comercial Azulona · piso 2",   // $7B CELADON_MART_2F
    "Centro Comercial Azulona · piso 3",   // $7C CELADON_MART_3F
    "Centro Comercial Azulona · piso 4",   // $7D CELADON_MART_4F
    "Centro Comercial Azulona · azotea",   // $7E CELADON_MART_ROOF
    "Centro Comercial Azulona · ascensor", // $7F CELADON_MART_ELEVATOR
    "Mansión Azulona · piso 1",            // $80 CELADON_MANSION_1F
    "Mansión Azulona · piso 2",            // $81 CELADON_MANSION_2F
    "Mansión Azulona · piso 3",            // $82 CELADON_MANSION_3F
    "Mansión Azulona · azotea",            // $83 CELADON_MANSION_ROOF
    "Mansión Azulona",                     // $84 CELADON_MANSION_ROOF_HOUSE
    "Centro Pokémon de Ciudad Azulona",    // $85 CELADON_POKECENTER
    "Gimnasio de Ciudad Azulona",          // $86 CELADON_GYM
    "Casino",                              // $87 GAME_CORNER
    "Centro Comercial Azulona · piso 5",   // $88 CELADON_MART_5F
    "Casino (premios)",                    // $89 GAME_CORNER_PRIZE_ROOM
    "Ciudad Azulona (casa)",               // $8A CELADON_DINER
    "Ciudad Azulona (casa)",               // $8B CELADON_CHIEF_HOUSE
    "Ciudad Azulona (casa)",               // $8C CELADON_HOTEL
    "Centro Pokémon de Pueblo Lavanda",    // $8D LAVENDER_POKECENTER
    "Torre Pokémon · piso 1",              // $8E POKEMON_TOWER_1F
    "Torre Pokémon · piso 2",              // $8F POKEMON_TOWER_2F
    "Torre Pokémon · piso 3",              // $90 POKEMON_TOWER_3F
    "Torre Pokémon · piso 4",              // $91 POKEMON_TOWER_4F
    "Torre Pokémon · piso 5",              // $92 POKEMON_TOWER_5F
    "Torre Pokémon · piso 6",              // $93 POKEMON_TOWER_6F
    "Torre Pokémon · piso 7",              // $94 POKEMON_TOWER_7F
    "Casa del Sr. Fuji",                   // $95 MR_FUJIS_HOUSE
    "Tienda de Pueblo Lavanda",            // $96 LAVENDER_MART
    "Pueblo Lavanda (casa)",               // $97 LAVENDER_CUBONE_HOUSE
    "Tienda de Ciudad Fucsia",             // $98 FUCHSIA_MART
    "Ciudad Fucsia (casa)",                // $99 FUCHSIA_BILLS_GRANDPAS_HOUSE
    "Centro Pokémon de Ciudad Fucsia",     // $9A FUCHSIA_POKECENTER
    "Casa del Guardián",                   // $9B WARDENS_HOUSE
    "Entrada de la Zona Safari",           // $9C SAFARI_ZONE_GATE
    "Gimnasio de Ciudad Fucsia",           // $9D FUCHSIA_GYM
    "Ciudad Fucsia (casa)",                // $9E FUCHSIA_MEETING_ROOM
    "Islas Espuma · sótano 1",             // $9F SEAFOAM_ISLANDS_B1F
    "Islas Espuma · sótano 2",             // $A0 SEAFOAM_ISLANDS_B2F
    "Islas Espuma · sótano 3",             // $A1 SEAFOAM_ISLANDS_B3F
    "Islas Espuma · sótano 4",             // $A2 SEAFOAM_ISLANDS_B4F
    "Ciudad Carmín (casa)",                // $A3 VERMILION_OLD_ROD_HOUSE
    "Ciudad Fucsia (casa)",                // $A4 FUCHSIA_GOOD_ROD_HOUSE
    "Mansión Pokémon · piso 1",            // $A5 POKEMON_MANSION_1F
    "Gimnasio de Isla Canela",             // $A6 CINNABAR_GYM
    "Laboratorio Pokémon",                 // $A7 CINNABAR_LAB
    "Laboratorio Pokémon",                 // $A8 CINNABAR_LAB_TRADE_ROOM
    "Laboratorio Pokémon",                 // $A9 CINNABAR_LAB_METRONOME_ROOM
    "Laboratorio Pokémon",                 // $AA CINNABAR_LAB_FOSSIL_ROOM
    "Centro Pokémon de Isla Canela",       // $AB CINNABAR_POKECENTER
    "Tienda de Isla Canela",               // $AC CINNABAR_MART
    "Tienda de Isla Canela",               // $AD CINNABAR_MART_COPY
    "Meseta Añil",                         // $AE INDIGO_PLATEAU_LOBBY
    "Casa de Copiona · piso 1",            // $AF COPYCATS_HOUSE_1F
    "Casa de Copiona · piso 2",            // $B0 COPYCATS_HOUSE_2F
    "Dojo Karate",                         // $B1 FIGHTING_DOJO
    "Gimnasio de Ciudad Azafrán",          // $B2 SAFFRON_GYM
    "Ciudad Azafrán (casa)",               // $B3 SAFFRON_PIDGEY_HOUSE
    "Tienda de Ciudad Azafrán",            // $B4 SAFFRON_MART
    "Silph S.A. · piso 1",                 // $B5 SILPH_CO_1F
    "Centro Pokémon de Ciudad Azafrán",    // $B6 SAFFRON_POKECENTER
    "Casa del Sr. Psíquico",               // $B7 MR_PSYCHICS_HOUSE
    "Ruta 15 (garita) · piso 1",           // $B8 ROUTE_15_GATE_1F
    "Ruta 15 (garita) · piso 2",           // $B9 ROUTE_15_GATE_2F
    "Ruta 16 (garita) · piso 1",           // $BA ROUTE_16_GATE_1F
    "Ruta 16 (garita) · piso 2",           // $BB ROUTE_16_GATE_2F
    "Ruta 16 (casa)",                      // $BC ROUTE_16_FLY_HOUSE
    "Ruta 12 (casa)",                      // $BD ROUTE_12_SUPER_ROD_HOUSE
    "Ruta 18 (garita) · piso 1",           // $BE ROUTE_18_GATE_1F
    "Ruta 18 (garita) · piso 2",           // $BF ROUTE_18_GATE_2F
    "Islas Espuma · piso 1",               // $C0 SEAFOAM_ISLANDS_1F
    "Ruta 22 (garita)",                    // $C1 ROUTE_22_GATE
    "Calle Victoria · piso 2",             // $C2 VICTORY_ROAD_2F
    "Ruta 12 (garita) · piso 2",           // $C3 ROUTE_12_GATE_2F
    "Ciudad Carmín (casa)",                // $C4 VERMILION_TRADE_HOUSE
    "Cueva Diglett",                       // $C5 DIGLETTS_CAVE
    "Calle Victoria · piso 3",             // $C6 VICTORY_ROAD_3F
    "Guarida Rocket · sótano 1",           // $C7 ROCKET_HIDEOUT_B1F
    "Guarida Rocket · sótano 2",           // $C8 ROCKET_HIDEOUT_B2F
    "Guarida Rocket · sótano 3",           // $C9 ROCKET_HIDEOUT_B3F
    "Guarida Rocket · sótano 4",           // $CA ROCKET_HIDEOUT_B4F
    "Guarida Rocket · ascensor",           // $CB ROCKET_HIDEOUT_ELEVATOR
    "",                                    // $CC UNUSED_MAP_CC
    "",                                    // $CD UNUSED_MAP_CD
    "",                                    // $CE UNUSED_MAP_CE
    "Silph S.A. · piso 2",                 // $CF SILPH_CO_2F
    "Silph S.A. · piso 3",                 // $D0 SILPH_CO_3F
    "Silph S.A. · piso 4",                 // $D1 SILPH_CO_4F
    "Silph S.A. · piso 5",                 // $D2 SILPH_CO_5F
    "Silph S.A. · piso 6",                 // $D3 SILPH_CO_6F
    "Silph S.A. · piso 7",                 // $D4 SILPH_CO_7F
    "Silph S.A. · piso 8",                 // $D5 SILPH_CO_8F
    "Mansión Pokémon · piso 2",            // $D6 POKEMON_MANSION_2F
    "Mansión Pokémon · piso 3",            // $D7 POKEMON_MANSION_3F
    "Mansión Pokémon · sótano 1",          // $D8 POKEMON_MANSION_B1F
    "Zona Safari (este)",                  // $D9 SAFARI_ZONE_EAST
    "Zona Safari (norte)",                 // $DA SAFARI_ZONE_NORTH
    "Zona Safari (oeste)",                 // $DB SAFARI_ZONE_WEST
    "Zona Safari (centro)",                // $DC SAFARI_ZONE_CENTER
    "Zona Safari (casa de descanso)",      // $DD SAFARI_ZONE_CENTER_REST_HOUSE
    "Zona Safari (casa secreta)",          // $DE SAFARI_ZONE_SECRET_HOUSE
    "Zona Safari (casa de descanso)",      // $DF SAFARI_ZONE_WEST_REST_HOUSE
    "Zona Safari (casa de descanso)",      // $E0 SAFARI_ZONE_EAST_REST_HOUSE
    "Zona Safari (casa de descanso)",      // $E1 SAFARI_ZONE_NORTH_REST_HOUSE
    "Cueva Celeste · piso 2",              // $E2 CERULEAN_CAVE_2F
    "Cueva Celeste · sótano 1",            // $E3 CERULEAN_CAVE_B1F
    "Cueva Celeste · piso 1",              // $E4 CERULEAN_CAVE_1F
    "Casa del Califica-nombres",           // $E5 NAME_RATERS_HOUSE
    "Ciudad Celeste (casa)",               // $E6 CERULEAN_BADGE_HOUSE
    "",                                    // $E7 UNUSED_MAP_E7
    "Túnel Roca · sótano 1",               // $E8 ROCK_TUNNEL_B1F
    "Silph S.A. · piso 9",                 // $E9 SILPH_CO_9F
    "Silph S.A. · piso 10",                // $EA SILPH_CO_10F
    "Silph S.A. · piso 11",                // $EB SILPH_CO_11F
    "Silph S.A. · ascensor",               // $EC SILPH_CO_ELEVATOR
    "",                                    // $ED UNUSED_MAP_ED
    "",                                    // $EE UNUSED_MAP_EE
    "Centro de intercambio",               // $EF TRADE_CENTER
    "Coliseo",                             // $F0 COLOSSEUM
    "",                                    // $F1 UNUSED_MAP_F1
    "",                                    // $F2 UNUSED_MAP_F2
    "",                                    // $F3 UNUSED_MAP_F3
    "",                                    // $F4 UNUSED_MAP_F4
    "Alto Mando: Lorelei",                 // $F5 LORELEIS_ROOM
    "Alto Mando: Bruno",                   // $F6 BRUNOS_ROOM
    "Alto Mando: Agatha",                  // $F7 AGATHAS_ROOM
];

pub(super) static RED: [&[Encounter]; MAP_COUNT] = [
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 15, 15, 50),
        e(SuperRod, 60, 15, 15, 50),
    ], // $00 PALLET_TOWN
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 15, 15, 50),
        e(SuperRod, 60, 15, 15, 50),
    ], // $01 VIRIDIAN_CITY
    &[],
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 54, 15, 15, 33),
        e(SuperRod, 118, 15, 15, 33),
        e(SuperRod, 98, 15, 15, 33),
    ], // $03 CERULEAN_CITY
    &[],
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 98, 15, 15, 50),
        e(SuperRod, 90, 15, 15, 50),
    ], // $05 VERMILION_CITY
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 61, 23, 23, 50),
        e(SuperRod, 79, 15, 15, 50),
    ], // $06 CELADON_CITY
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 119, 23, 23, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
        e(SuperRod, 129, 15, 15, 25),
    ], // $07 FUCHSIA_CITY
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $08 CINNABAR_ISLAND
    &[],
    &[],
    &[],
    &[e(Grass, 16, 2, 5, 50), e(Grass, 19, 2, 4, 50)], // $0C ROUTE_1
    &[
        e(Grass, 19, 2, 5, 40),
        e(Grass, 16, 3, 5, 45),
        e(Grass, 13, 3, 5, 15),
    ], // $0D ROUTE_2
    &[
        e(Grass, 16, 6, 8, 45),
        e(Grass, 21, 5, 8, 45),
        e(Grass, 39, 3, 7, 11),
    ], // $0E ROUTE_3
    &[
        e(Grass, 19, 8, 12, 40),
        e(Grass, 21, 8, 12, 35),
        e(Grass, 23, 6, 12, 25),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 54, 15, 15, 33),
        e(SuperRod, 118, 15, 15, 33),
        e(SuperRod, 98, 15, 15, 33),
    ], // $0F ROUTE_4
    &[
        e(Grass, 43, 13, 16, 35),
        e(Grass, 16, 13, 16, 40),
        e(Grass, 56, 10, 16, 25),
    ], // $10 ROUTE_5
    &[
        e(Grass, 43, 13, 16, 35),
        e(Grass, 16, 13, 16, 40),
        e(Grass, 56, 10, 16, 25),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 98, 15, 15, 50),
        e(SuperRod, 90, 15, 15, 50),
    ], // $11 ROUTE_6
    &[
        e(Grass, 16, 19, 22, 30),
        e(Grass, 43, 19, 22, 30),
        e(Grass, 56, 17, 20, 30),
        e(Grass, 58, 18, 20, 10),
    ], // $12 ROUTE_7
    &[
        e(Grass, 16, 18, 20, 30),
        e(Grass, 56, 18, 20, 30),
        e(Grass, 23, 17, 19, 20),
        e(Grass, 58, 15, 18, 20),
    ], // $13 ROUTE_8
    &[
        e(Grass, 19, 14, 17, 40),
        e(Grass, 21, 13, 17, 35),
        e(Grass, 23, 11, 17, 25),
    ], // $14 ROUTE_9
    &[
        e(Grass, 100, 14, 17, 40),
        e(Grass, 21, 13, 17, 35),
        e(Grass, 23, 11, 17, 25),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 61, 23, 23, 50),
        e(SuperRod, 79, 15, 15, 50),
    ], // $15 ROUTE_10
    &[
        e(Grass, 23, 12, 15, 40),
        e(Grass, 21, 13, 17, 35),
        e(Grass, 96, 9, 15, 25),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 98, 15, 15, 50),
        e(SuperRod, 90, 15, 15, 50),
    ], // $16 ROUTE_11
    &[
        e(Grass, 43, 22, 26, 35),
        e(Grass, 16, 23, 27, 40),
        e(Grass, 48, 24, 26, 20),
        e(Grass, 44, 28, 30, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 5, 5, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
        e(SuperRod, 129, 15, 15, 25),
    ], // $17 ROUTE_12
    &[
        e(Grass, 43, 22, 26, 35),
        e(Grass, 16, 25, 27, 35),
        e(Grass, 48, 24, 26, 20),
        e(Grass, 132, 25, 25, 5),
        e(Grass, 44, 28, 30, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 5, 5, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
        e(SuperRod, 129, 15, 15, 25),
    ], // $18 ROUTE_13
    &[
        e(Grass, 43, 22, 26, 35),
        e(Grass, 16, 26, 26, 20),
        e(Grass, 132, 23, 23, 15),
        e(Grass, 48, 24, 26, 20),
        e(Grass, 44, 30, 30, 5),
        e(Grass, 17, 28, 30, 5),
    ], // $19 ROUTE_14
    &[
        e(Grass, 43, 22, 26, 35),
        e(Grass, 132, 26, 26, 20),
        e(Grass, 16, 23, 23, 15),
        e(Grass, 48, 26, 28, 20),
        e(Grass, 44, 30, 30, 5),
        e(Grass, 17, 28, 30, 5),
    ], // $1A ROUTE_15
    &[
        e(Grass, 21, 20, 22, 40),
        e(Grass, 19, 18, 22, 30),
        e(Grass, 84, 18, 22, 25),
        e(Grass, 20, 23, 25, 5),
    ], // $1B ROUTE_16
    &[
        e(Grass, 21, 20, 22, 40),
        e(Grass, 20, 25, 29, 30),
        e(Grass, 84, 24, 28, 25),
        e(Grass, 22, 25, 27, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 5, 5, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
        e(SuperRod, 129, 15, 15, 25),
    ], // $1C ROUTE_17
    &[
        e(Grass, 21, 20, 22, 40),
        e(Grass, 20, 25, 29, 20),
        e(Grass, 84, 24, 28, 25),
        e(Grass, 22, 25, 29, 15),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 5, 5, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
        e(SuperRod, 129, 15, 15, 25),
    ], // $1D ROUTE_18
    &[
        e(Surf, 72, 5, 40, 100),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $1E ROUTE_19
    &[
        e(Surf, 72, 5, 40, 100),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $1F ROUTE_20
    &[
        e(Grass, 19, 21, 23, 30),
        e(Grass, 16, 21, 23, 30),
        e(Grass, 20, 30, 30, 15),
        e(Grass, 17, 30, 32, 15),
        e(Grass, 114, 28, 32, 11),
        e(Surf, 72, 5, 40, 100),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $20 ROUTE_21
    &[
        e(Grass, 19, 2, 4, 45),
        e(Grass, 32, 2, 4, 39),
        e(Grass, 21, 3, 5, 10),
        e(Grass, 29, 3, 4, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 118, 15, 15, 50),
        e(SuperRod, 60, 15, 15, 50),
    ], // $21 ROUTE_22
    &[
        e(Grass, 23, 26, 26, 20),
        e(Grass, 132, 33, 43, 35),
        e(Grass, 21, 26, 26, 15),
        e(Grass, 22, 38, 43, 25),
        e(Grass, 24, 41, 41, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 80, 23, 23, 25),
        e(SuperRod, 119, 23, 23, 25),
        e(SuperRod, 99, 23, 23, 25),
        e(SuperRod, 117, 23, 23, 25),
    ], // $22 ROUTE_23
    &[
        e(Grass, 13, 7, 7, 20),
        e(Grass, 14, 8, 8, 20),
        e(Grass, 16, 12, 13, 20),
        e(Grass, 43, 12, 14, 25),
        e(Grass, 63, 8, 12, 15),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 54, 15, 15, 33),
        e(SuperRod, 118, 15, 15, 33),
        e(SuperRod, 98, 15, 15, 33),
    ], // $23 ROUTE_24
    &[
        e(Grass, 13, 8, 8, 20),
        e(Grass, 14, 9, 9, 20),
        e(Grass, 16, 13, 13, 15),
        e(Grass, 43, 12, 14, 25),
        e(Grass, 63, 10, 12, 15),
        e(Grass, 11, 7, 7, 4),
        e(Grass, 10, 8, 8, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 54, 15, 15, 33),
        e(SuperRod, 118, 15, 15, 33),
        e(SuperRod, 98, 15, 15, 33),
    ], // $24 ROUTE_25
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Grass, 13, 3, 5, 45),
        e(Grass, 14, 4, 6, 39),
        e(Grass, 11, 4, 4, 5),
        e(Grass, 10, 3, 3, 5),
        e(Grass, 25, 3, 5, 5),
    ], // $33 VIRIDIAN_FOREST
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 41, 6, 11, 79),
        e(Cave, 74, 8, 10, 15),
        e(Cave, 46, 8, 8, 5),
        e(Cave, 35, 8, 8, 1),
    ], // $3B MT_MOON_1F
    &[
        e(Cave, 41, 7, 11, 60),
        e(Cave, 74, 7, 9, 26),
        e(Cave, 46, 10, 10, 10),
        e(Cave, 35, 9, 9, 4),
    ], // $3C MT_MOON_B1F
    &[
        e(Cave, 41, 9, 12, 49),
        e(Cave, 74, 9, 10, 30),
        e(Cave, 46, 10, 12, 15),
        e(Cave, 35, 10, 12, 6),
    ], // $3D MT_MOON_B2F
    &[],
    &[],
    &[],
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 54, 15, 15, 33),
        e(SuperRod, 118, 15, 15, 33),
        e(SuperRod, 98, 15, 15, 33),
    ], // $41 CERULEAN_GYM
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 41, 15, 18, 55),
        e(Cave, 74, 16, 17, 25),
        e(Cave, 66, 15, 17, 15),
        e(Cave, 95, 13, 15, 5),
    ], // $52 ROCK_TUNNEL_1F
    &[
        e(Cave, 100, 21, 23, 30),
        e(Cave, 81, 21, 23, 30),
        e(Cave, 25, 20, 24, 25),
        e(Cave, 82, 32, 35, 10),
        e(Cave, 125, 33, 36, 5),
    ], // $53 POWER_PLANT
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 98, 15, 15, 50),
        e(SuperRod, 90, 15, 15, 50),
    ], // $5E VERMILION_DOCK
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 66, 24, 24, 20),
        e(Cave, 74, 26, 26, 20),
        e(Cave, 41, 22, 22, 15),
        e(Cave, 95, 36, 42, 29),
        e(Cave, 75, 41, 41, 5),
        e(Cave, 42, 41, 41, 5),
        e(Cave, 67, 42, 42, 4),
        e(Cave, 105, 43, 43, 1),
    ], // $6C VICTORY_ROAD_1F
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 92, 18, 24, 89),
        e(Cave, 104, 20, 22, 9),
        e(Cave, 93, 25, 25, 1),
    ], // $90 POKEMON_TOWER_3F
    &[
        e(Cave, 92, 18, 24, 86),
        e(Cave, 93, 25, 25, 5),
        e(Cave, 104, 20, 22, 9),
    ], // $91 POKEMON_TOWER_4F
    &[
        e(Cave, 92, 18, 24, 86),
        e(Cave, 93, 25, 25, 5),
        e(Cave, 104, 20, 22, 9),
    ], // $92 POKEMON_TOWER_5F
    &[
        e(Cave, 92, 19, 24, 84),
        e(Cave, 93, 26, 28, 6),
        e(Cave, 104, 22, 24, 9),
    ], // $93 POKEMON_TOWER_6F
    &[
        e(Cave, 92, 20, 24, 75),
        e(Cave, 93, 28, 30, 15),
        e(Cave, 104, 22, 24, 10),
    ], // $94 POKEMON_TOWER_7F
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 120, 30, 30, 20),
        e(Cave, 116, 30, 32, 30),
        e(Cave, 90, 32, 32, 15),
        e(Cave, 79, 28, 30, 15),
        e(Cave, 86, 28, 30, 15),
        e(Cave, 87, 38, 38, 4),
        e(Cave, 117, 37, 37, 1),
    ], // $9F SEAFOAM_ISLANDS_B1F
    &[
        e(Cave, 86, 30, 32, 35),
        e(Cave, 79, 30, 32, 30),
        e(Cave, 116, 28, 30, 15),
        e(Cave, 120, 30, 30, 10),
        e(Cave, 90, 28, 28, 5),
        e(Cave, 42, 30, 30, 4),
        e(Cave, 80, 37, 37, 1),
    ], // $A0 SEAFOAM_ISLANDS_B2F
    &[
        e(Cave, 79, 31, 33, 35),
        e(Cave, 86, 31, 33, 30),
        e(Cave, 116, 29, 31, 15),
        e(Cave, 90, 29, 31, 15),
        e(Cave, 117, 39, 39, 4),
        e(Cave, 87, 37, 37, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $A1 SEAFOAM_ISLANDS_B3F
    &[
        e(Cave, 116, 31, 33, 35),
        e(Cave, 90, 31, 33, 30),
        e(Cave, 79, 29, 31, 15),
        e(Cave, 86, 29, 31, 15),
        e(Cave, 80, 39, 39, 4),
        e(Cave, 42, 32, 32, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $A2 SEAFOAM_ISLANDS_B4F
    &[],
    &[],
    &[
        e(Cave, 109, 30, 32, 40),
        e(Cave, 77, 28, 34, 40),
        e(Cave, 58, 34, 34, 10),
        e(Cave, 88, 30, 30, 5),
        e(Cave, 110, 37, 37, 4),
        e(Cave, 89, 39, 39, 1),
    ], // $A5 POKEMON_MANSION_1F
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 86, 30, 30, 20),
        e(Cave, 79, 30, 30, 20),
        e(Cave, 90, 28, 30, 20),
        e(Cave, 116, 28, 30, 20),
        e(Cave, 41, 21, 21, 10),
        e(Cave, 42, 29, 29, 5),
        e(Cave, 54, 28, 28, 5),
        e(Cave, 55, 38, 38, 1),
    ], // $C0 SEAFOAM_ISLANDS_1F
    &[],
    &[
        e(Cave, 66, 22, 22, 20),
        e(Cave, 74, 24, 24, 20),
        e(Cave, 41, 26, 26, 15),
        e(Cave, 95, 36, 42, 29),
        e(Cave, 67, 41, 41, 5),
        e(Cave, 42, 40, 40, 5),
        e(Cave, 105, 40, 40, 4),
        e(Cave, 75, 43, 43, 1),
    ], // $C2 VICTORY_ROAD_2F
    &[],
    &[],
    &[e(Cave, 50, 15, 22, 95), e(Cave, 51, 29, 31, 5)], // $C5 DIGLETTS_CAVE
    &[
        e(Cave, 66, 24, 24, 20),
        e(Cave, 74, 26, 26, 20),
        e(Cave, 41, 22, 22, 15),
        e(Cave, 95, 42, 45, 20),
        e(Cave, 49, 40, 40, 10),
        e(Cave, 75, 43, 43, 5),
        e(Cave, 42, 41, 41, 5),
        e(Cave, 67, 42, 45, 5),
    ], // $C6 VICTORY_ROAD_3F
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 58, 32, 32, 20),
        e(Cave, 109, 30, 34, 45),
        e(Cave, 77, 28, 32, 25),
        e(Cave, 88, 30, 30, 5),
        e(Cave, 110, 39, 39, 4),
        e(Cave, 89, 37, 37, 1),
    ], // $D6 POKEMON_MANSION_2F
    &[
        e(Cave, 109, 31, 35, 35),
        e(Cave, 58, 33, 33, 20),
        e(Cave, 77, 32, 36, 24),
        e(Cave, 110, 38, 40, 15),
        e(Cave, 88, 34, 34, 5),
        e(Cave, 89, 42, 42, 1),
    ], // $D7 POKEMON_MANSION_3F
    &[
        e(Cave, 109, 31, 33, 50),
        e(Cave, 58, 35, 35, 15),
        e(Cave, 77, 32, 34, 15),
        e(Cave, 110, 40, 42, 14),
        e(Cave, 88, 35, 35, 5),
        e(Cave, 89, 42, 42, 1),
    ], // $D8 POKEMON_MANSION_B1F
    &[
        e(Grass, 32, 24, 24, 20),
        e(Grass, 84, 26, 26, 20),
        e(Grass, 46, 22, 22, 15),
        e(Grass, 102, 23, 25, 20),
        e(Grass, 33, 33, 33, 10),
        e(Grass, 29, 24, 24, 5),
        e(Grass, 47, 25, 25, 5),
        e(Grass, 115, 25, 25, 4),
        e(Grass, 123, 28, 28, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 147, 15, 15, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 54, 15, 15, 25),
        e(SuperRod, 79, 15, 15, 25),
    ], // $D9 SAFARI_ZONE_EAST
    &[
        e(Grass, 32, 22, 22, 20),
        e(Grass, 111, 26, 26, 20),
        e(Grass, 46, 23, 23, 15),
        e(Grass, 102, 25, 27, 20),
        e(Grass, 33, 30, 30, 10),
        e(Grass, 30, 30, 30, 5),
        e(Grass, 49, 32, 32, 5),
        e(Grass, 113, 26, 26, 4),
        e(Grass, 128, 28, 28, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 147, 15, 15, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 54, 15, 15, 25),
        e(SuperRod, 79, 15, 15, 25),
    ], // $DA SAFARI_ZONE_NORTH
    &[
        e(Grass, 32, 25, 25, 20),
        e(Grass, 84, 26, 26, 20),
        e(Grass, 48, 23, 23, 15),
        e(Grass, 102, 24, 26, 20),
        e(Grass, 33, 33, 33, 10),
        e(Grass, 29, 25, 25, 5),
        e(Grass, 49, 31, 31, 5),
        e(Grass, 128, 26, 26, 4),
        e(Grass, 115, 28, 28, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 147, 15, 15, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 54, 15, 15, 25),
        e(SuperRod, 79, 15, 15, 25),
    ], // $DB SAFARI_ZONE_WEST
    &[
        e(Grass, 32, 22, 22, 20),
        e(Grass, 111, 25, 25, 20),
        e(Grass, 48, 22, 22, 15),
        e(Grass, 102, 24, 25, 20),
        e(Grass, 33, 31, 31, 10),
        e(Grass, 30, 31, 31, 5),
        e(Grass, 47, 30, 30, 5),
        e(Grass, 123, 23, 23, 4),
        e(Grass, 113, 23, 23, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 147, 15, 15, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 54, 15, 15, 25),
        e(SuperRod, 79, 15, 15, 25),
    ], // $DC SAFARI_ZONE_CENTER
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 85, 51, 51, 20),
        e(Cave, 49, 51, 51, 20),
        e(Cave, 64, 51, 51, 15),
        e(Cave, 112, 52, 52, 10),
        e(Cave, 105, 52, 52, 10),
        e(Cave, 101, 52, 52, 10),
        e(Cave, 113, 56, 56, 5),
        e(Cave, 40, 54, 54, 5),
        e(Cave, 132, 55, 60, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 80, 23, 23, 25),
        e(SuperRod, 119, 23, 23, 25),
        e(SuperRod, 99, 23, 23, 25),
        e(SuperRod, 117, 23, 23, 25),
    ], // $E2 CERULEAN_CAVE_2F
    &[
        e(Cave, 112, 55, 55, 20),
        e(Cave, 105, 55, 55, 20),
        e(Cave, 101, 55, 55, 15),
        e(Cave, 113, 64, 64, 10),
        e(Cave, 47, 64, 64, 10),
        e(Cave, 26, 64, 64, 10),
        e(Cave, 24, 57, 57, 5),
        e(Cave, 132, 63, 67, 11),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 80, 23, 23, 25),
        e(SuperRod, 119, 23, 23, 25),
        e(SuperRod, 99, 23, 23, 25),
        e(SuperRod, 117, 23, 23, 25),
    ], // $E3 CERULEAN_CAVE_B1F
    &[
        e(Cave, 42, 46, 46, 20),
        e(Cave, 97, 46, 46, 20),
        e(Cave, 82, 46, 46, 15),
        e(Cave, 85, 49, 49, 10),
        e(Cave, 49, 49, 49, 10),
        e(Cave, 24, 52, 52, 10),
        e(Cave, 64, 49, 49, 5),
        e(Cave, 47, 52, 52, 5),
        e(Cave, 26, 53, 53, 4),
        e(Cave, 132, 53, 53, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 80, 23, 23, 25),
        e(SuperRod, 119, 23, 23, 25),
        e(SuperRod, 99, 23, 23, 25),
        e(SuperRod, 117, 23, 23, 25),
    ], // $E4 CERULEAN_CAVE_1F
    &[],
    &[],
    &[],
    &[
        e(Cave, 41, 16, 18, 50),
        e(Cave, 74, 16, 18, 26),
        e(Cave, 66, 15, 17, 15),
        e(Cave, 95, 13, 17, 9),
    ], // $E8 ROCK_TUNNEL_B1F
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
];

pub(super) static BLUE: [&[Encounter]; MAP_COUNT] = [
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 15, 15, 50),
        e(SuperRod, 60, 15, 15, 50),
    ], // $00 PALLET_TOWN
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 15, 15, 50),
        e(SuperRod, 60, 15, 15, 50),
    ], // $01 VIRIDIAN_CITY
    &[],
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 54, 15, 15, 33),
        e(SuperRod, 118, 15, 15, 33),
        e(SuperRod, 98, 15, 15, 33),
    ], // $03 CERULEAN_CITY
    &[],
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 98, 15, 15, 50),
        e(SuperRod, 90, 15, 15, 50),
    ], // $05 VERMILION_CITY
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 61, 23, 23, 50),
        e(SuperRod, 79, 15, 15, 50),
    ], // $06 CELADON_CITY
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 119, 23, 23, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
        e(SuperRod, 129, 15, 15, 25),
    ], // $07 FUCHSIA_CITY
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $08 CINNABAR_ISLAND
    &[],
    &[],
    &[],
    &[e(Grass, 16, 2, 5, 50), e(Grass, 19, 2, 4, 50)], // $0C ROUTE_1
    &[
        e(Grass, 19, 2, 5, 40),
        e(Grass, 16, 3, 5, 45),
        e(Grass, 10, 3, 5, 15),
    ], // $0D ROUTE_2
    &[
        e(Grass, 16, 6, 8, 45),
        e(Grass, 21, 5, 8, 45),
        e(Grass, 39, 3, 7, 11),
    ], // $0E ROUTE_3
    &[
        e(Grass, 19, 8, 12, 40),
        e(Grass, 21, 8, 12, 35),
        e(Grass, 27, 6, 12, 25),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 54, 15, 15, 33),
        e(SuperRod, 118, 15, 15, 33),
        e(SuperRod, 98, 15, 15, 33),
    ], // $0F ROUTE_4
    &[
        e(Grass, 69, 13, 16, 35),
        e(Grass, 16, 13, 16, 40),
        e(Grass, 52, 10, 16, 25),
    ], // $10 ROUTE_5
    &[
        e(Grass, 69, 13, 16, 35),
        e(Grass, 16, 13, 16, 40),
        e(Grass, 52, 10, 16, 25),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 98, 15, 15, 50),
        e(SuperRod, 90, 15, 15, 50),
    ], // $11 ROUTE_6
    &[
        e(Grass, 16, 19, 22, 30),
        e(Grass, 69, 19, 22, 30),
        e(Grass, 52, 17, 20, 30),
        e(Grass, 37, 18, 20, 10),
    ], // $12 ROUTE_7
    &[
        e(Grass, 16, 18, 20, 30),
        e(Grass, 52, 18, 20, 30),
        e(Grass, 27, 17, 19, 20),
        e(Grass, 37, 15, 18, 20),
    ], // $13 ROUTE_8
    &[
        e(Grass, 19, 14, 17, 40),
        e(Grass, 21, 13, 17, 35),
        e(Grass, 27, 11, 17, 25),
    ], // $14 ROUTE_9
    &[
        e(Grass, 100, 14, 17, 40),
        e(Grass, 21, 13, 17, 35),
        e(Grass, 27, 11, 17, 25),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 61, 23, 23, 50),
        e(SuperRod, 79, 15, 15, 50),
    ], // $15 ROUTE_10
    &[
        e(Grass, 27, 12, 15, 40),
        e(Grass, 21, 13, 17, 35),
        e(Grass, 96, 9, 15, 25),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 98, 15, 15, 50),
        e(SuperRod, 90, 15, 15, 50),
    ], // $16 ROUTE_11
    &[
        e(Grass, 69, 22, 26, 35),
        e(Grass, 16, 23, 27, 40),
        e(Grass, 48, 24, 26, 20),
        e(Grass, 70, 28, 30, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 5, 5, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
        e(SuperRod, 129, 15, 15, 25),
    ], // $17 ROUTE_12
    &[
        e(Grass, 69, 22, 26, 35),
        e(Grass, 16, 25, 27, 35),
        e(Grass, 48, 24, 26, 20),
        e(Grass, 132, 25, 25, 5),
        e(Grass, 70, 28, 30, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 5, 5, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
        e(SuperRod, 129, 15, 15, 25),
    ], // $18 ROUTE_13
    &[
        e(Grass, 69, 22, 26, 35),
        e(Grass, 16, 26, 26, 20),
        e(Grass, 132, 23, 23, 15),
        e(Grass, 48, 24, 26, 20),
        e(Grass, 70, 30, 30, 5),
        e(Grass, 17, 28, 30, 5),
    ], // $19 ROUTE_14
    &[
        e(Grass, 69, 22, 26, 35),
        e(Grass, 132, 26, 26, 20),
        e(Grass, 16, 23, 23, 15),
        e(Grass, 48, 26, 28, 20),
        e(Grass, 70, 30, 30, 5),
        e(Grass, 17, 28, 30, 5),
    ], // $1A ROUTE_15
    &[
        e(Grass, 21, 20, 22, 40),
        e(Grass, 19, 18, 22, 30),
        e(Grass, 84, 18, 22, 25),
        e(Grass, 20, 23, 25, 5),
    ], // $1B ROUTE_16
    &[
        e(Grass, 21, 20, 22, 40),
        e(Grass, 20, 25, 29, 30),
        e(Grass, 84, 24, 28, 25),
        e(Grass, 22, 25, 27, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 5, 5, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
        e(SuperRod, 129, 15, 15, 25),
    ], // $1C ROUTE_17
    &[
        e(Grass, 21, 20, 22, 40),
        e(Grass, 20, 25, 29, 20),
        e(Grass, 84, 24, 28, 25),
        e(Grass, 22, 25, 29, 15),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 72, 5, 5, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
        e(SuperRod, 129, 15, 15, 25),
    ], // $1D ROUTE_18
    &[
        e(Surf, 72, 5, 40, 100),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $1E ROUTE_19
    &[
        e(Surf, 72, 5, 40, 100),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $1F ROUTE_20
    &[
        e(Grass, 19, 21, 23, 30),
        e(Grass, 16, 21, 23, 30),
        e(Grass, 20, 30, 30, 15),
        e(Grass, 17, 30, 32, 15),
        e(Grass, 114, 28, 32, 11),
        e(Surf, 72, 5, 40, 100),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $20 ROUTE_21
    &[
        e(Grass, 19, 2, 4, 45),
        e(Grass, 29, 2, 4, 39),
        e(Grass, 21, 3, 5, 10),
        e(Grass, 32, 3, 4, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 118, 15, 15, 50),
        e(SuperRod, 60, 15, 15, 50),
    ], // $21 ROUTE_22
    &[
        e(Grass, 27, 26, 26, 20),
        e(Grass, 132, 33, 43, 35),
        e(Grass, 21, 26, 26, 15),
        e(Grass, 22, 38, 43, 25),
        e(Grass, 28, 41, 41, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 80, 23, 23, 25),
        e(SuperRod, 119, 23, 23, 25),
        e(SuperRod, 99, 23, 23, 25),
        e(SuperRod, 117, 23, 23, 25),
    ], // $22 ROUTE_23
    &[
        e(Grass, 10, 7, 7, 20),
        e(Grass, 11, 8, 8, 20),
        e(Grass, 16, 12, 13, 20),
        e(Grass, 69, 12, 14, 25),
        e(Grass, 63, 8, 12, 15),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 54, 15, 15, 33),
        e(SuperRod, 118, 15, 15, 33),
        e(SuperRod, 98, 15, 15, 33),
    ], // $23 ROUTE_24
    &[
        e(Grass, 10, 8, 8, 20),
        e(Grass, 11, 9, 9, 20),
        e(Grass, 16, 13, 13, 15),
        e(Grass, 69, 12, 14, 25),
        e(Grass, 63, 10, 12, 15),
        e(Grass, 14, 7, 7, 4),
        e(Grass, 13, 8, 8, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 54, 15, 15, 33),
        e(SuperRod, 118, 15, 15, 33),
        e(SuperRod, 98, 15, 15, 33),
    ], // $24 ROUTE_25
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Grass, 10, 3, 5, 45),
        e(Grass, 11, 4, 6, 39),
        e(Grass, 14, 4, 4, 5),
        e(Grass, 13, 3, 3, 5),
        e(Grass, 25, 3, 5, 5),
    ], // $33 VIRIDIAN_FOREST
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 41, 6, 11, 79),
        e(Cave, 74, 8, 10, 15),
        e(Cave, 46, 8, 8, 5),
        e(Cave, 35, 8, 8, 1),
    ], // $3B MT_MOON_1F
    &[
        e(Cave, 41, 7, 11, 60),
        e(Cave, 74, 7, 9, 26),
        e(Cave, 46, 10, 10, 10),
        e(Cave, 35, 9, 9, 4),
    ], // $3C MT_MOON_B1F
    &[
        e(Cave, 41, 9, 12, 49),
        e(Cave, 74, 9, 10, 30),
        e(Cave, 46, 10, 12, 15),
        e(Cave, 35, 10, 12, 6),
    ], // $3D MT_MOON_B2F
    &[],
    &[],
    &[],
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 54, 15, 15, 33),
        e(SuperRod, 118, 15, 15, 33),
        e(SuperRod, 98, 15, 15, 33),
    ], // $41 CERULEAN_GYM
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 41, 15, 18, 55),
        e(Cave, 74, 16, 17, 25),
        e(Cave, 66, 15, 17, 15),
        e(Cave, 95, 13, 15, 5),
    ], // $52 ROCK_TUNNEL_1F
    &[
        e(Cave, 100, 21, 23, 30),
        e(Cave, 81, 21, 23, 30),
        e(Cave, 25, 20, 24, 25),
        e(Cave, 82, 32, 35, 10),
        e(Cave, 26, 33, 36, 5),
    ], // $53 POWER_PLANT
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 98, 15, 15, 50),
        e(SuperRod, 90, 15, 15, 50),
    ], // $5E VERMILION_DOCK
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 66, 24, 24, 20),
        e(Cave, 74, 26, 26, 20),
        e(Cave, 41, 22, 22, 15),
        e(Cave, 95, 36, 42, 29),
        e(Cave, 75, 41, 41, 5),
        e(Cave, 42, 41, 41, 5),
        e(Cave, 67, 42, 42, 4),
        e(Cave, 105, 43, 43, 1),
    ], // $6C VICTORY_ROAD_1F
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 92, 18, 24, 89),
        e(Cave, 104, 20, 22, 9),
        e(Cave, 93, 25, 25, 1),
    ], // $90 POKEMON_TOWER_3F
    &[
        e(Cave, 92, 18, 24, 86),
        e(Cave, 93, 25, 25, 5),
        e(Cave, 104, 20, 22, 9),
    ], // $91 POKEMON_TOWER_4F
    &[
        e(Cave, 92, 18, 24, 86),
        e(Cave, 93, 25, 25, 5),
        e(Cave, 104, 20, 22, 9),
    ], // $92 POKEMON_TOWER_5F
    &[
        e(Cave, 92, 19, 24, 84),
        e(Cave, 93, 26, 28, 6),
        e(Cave, 104, 22, 24, 9),
    ], // $93 POKEMON_TOWER_6F
    &[
        e(Cave, 92, 20, 24, 75),
        e(Cave, 93, 28, 30, 15),
        e(Cave, 104, 22, 24, 10),
    ], // $94 POKEMON_TOWER_7F
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 90, 30, 30, 20),
        e(Cave, 98, 30, 32, 30),
        e(Cave, 120, 32, 32, 15),
        e(Cave, 54, 28, 30, 15),
        e(Cave, 86, 28, 30, 15),
        e(Cave, 87, 38, 38, 4),
        e(Cave, 99, 37, 37, 1),
    ], // $9F SEAFOAM_ISLANDS_B1F
    &[
        e(Cave, 86, 30, 32, 35),
        e(Cave, 54, 30, 32, 30),
        e(Cave, 98, 28, 30, 15),
        e(Cave, 90, 30, 30, 10),
        e(Cave, 120, 28, 28, 5),
        e(Cave, 42, 30, 30, 4),
        e(Cave, 55, 37, 37, 1),
    ], // $A0 SEAFOAM_ISLANDS_B2F
    &[
        e(Cave, 54, 31, 33, 35),
        e(Cave, 86, 31, 33, 30),
        e(Cave, 98, 29, 31, 15),
        e(Cave, 120, 29, 31, 15),
        e(Cave, 99, 39, 39, 4),
        e(Cave, 87, 37, 37, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $A1 SEAFOAM_ISLANDS_B3F
    &[
        e(Cave, 98, 31, 33, 35),
        e(Cave, 120, 31, 33, 30),
        e(Cave, 54, 29, 31, 15),
        e(Cave, 86, 29, 31, 15),
        e(Cave, 55, 39, 39, 4),
        e(Cave, 42, 32, 32, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 120, 15, 15, 25),
        e(SuperRod, 116, 15, 15, 25),
        e(SuperRod, 90, 15, 15, 25),
        e(SuperRod, 118, 15, 15, 25),
    ], // $A2 SEAFOAM_ISLANDS_B4F
    &[],
    &[],
    &[
        e(Cave, 88, 30, 32, 40),
        e(Cave, 77, 28, 34, 40),
        e(Cave, 37, 34, 34, 10),
        e(Cave, 109, 30, 30, 5),
        e(Cave, 89, 37, 37, 4),
        e(Cave, 110, 39, 39, 1),
    ], // $A5 POKEMON_MANSION_1F
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 86, 30, 30, 20),
        e(Cave, 54, 30, 30, 20),
        e(Cave, 120, 28, 30, 20),
        e(Cave, 98, 28, 30, 20),
        e(Cave, 41, 21, 21, 10),
        e(Cave, 42, 29, 29, 5),
        e(Cave, 79, 28, 28, 5),
        e(Cave, 80, 38, 38, 1),
    ], // $C0 SEAFOAM_ISLANDS_1F
    &[],
    &[
        e(Cave, 66, 22, 22, 20),
        e(Cave, 74, 24, 24, 20),
        e(Cave, 41, 26, 26, 15),
        e(Cave, 95, 36, 42, 29),
        e(Cave, 67, 41, 41, 5),
        e(Cave, 42, 40, 40, 5),
        e(Cave, 105, 40, 40, 4),
        e(Cave, 75, 43, 43, 1),
    ], // $C2 VICTORY_ROAD_2F
    &[],
    &[],
    &[e(Cave, 50, 15, 22, 95), e(Cave, 51, 29, 31, 5)], // $C5 DIGLETTS_CAVE
    &[
        e(Cave, 66, 24, 24, 20),
        e(Cave, 74, 26, 26, 20),
        e(Cave, 41, 22, 22, 15),
        e(Cave, 95, 42, 45, 20),
        e(Cave, 49, 40, 40, 10),
        e(Cave, 75, 43, 43, 5),
        e(Cave, 42, 41, 41, 5),
        e(Cave, 67, 42, 45, 5),
    ], // $C6 VICTORY_ROAD_3F
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 37, 32, 32, 20),
        e(Cave, 88, 30, 34, 45),
        e(Cave, 77, 28, 32, 25),
        e(Cave, 109, 30, 30, 5),
        e(Cave, 89, 39, 39, 4),
        e(Cave, 110, 37, 37, 1),
    ], // $D6 POKEMON_MANSION_2F
    &[
        e(Cave, 88, 31, 35, 35),
        e(Cave, 37, 33, 33, 20),
        e(Cave, 77, 32, 36, 14),
        e(Cave, 126, 34, 34, 10),
        e(Cave, 89, 38, 40, 15),
        e(Cave, 109, 34, 34, 5),
        e(Cave, 110, 42, 42, 1),
    ], // $D7 POKEMON_MANSION_3F
    &[
        e(Cave, 88, 31, 33, 50),
        e(Cave, 37, 35, 35, 15),
        e(Cave, 77, 32, 34, 15),
        e(Cave, 89, 40, 40, 10),
        e(Cave, 109, 35, 35, 5),
        e(Cave, 126, 38, 38, 4),
        e(Cave, 110, 42, 42, 1),
    ], // $D8 POKEMON_MANSION_B1F
    &[
        e(Grass, 29, 24, 24, 20),
        e(Grass, 84, 26, 26, 20),
        e(Grass, 46, 22, 22, 15),
        e(Grass, 102, 23, 25, 20),
        e(Grass, 30, 33, 33, 10),
        e(Grass, 32, 24, 24, 5),
        e(Grass, 47, 25, 25, 5),
        e(Grass, 115, 25, 25, 4),
        e(Grass, 127, 28, 28, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 147, 15, 15, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 54, 15, 15, 25),
        e(SuperRod, 79, 15, 15, 25),
    ], // $D9 SAFARI_ZONE_EAST
    &[
        e(Grass, 29, 22, 22, 20),
        e(Grass, 111, 26, 26, 20),
        e(Grass, 46, 23, 23, 15),
        e(Grass, 102, 25, 27, 20),
        e(Grass, 30, 30, 30, 10),
        e(Grass, 33, 30, 30, 5),
        e(Grass, 49, 32, 32, 5),
        e(Grass, 113, 26, 26, 4),
        e(Grass, 128, 28, 28, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 147, 15, 15, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 54, 15, 15, 25),
        e(SuperRod, 79, 15, 15, 25),
    ], // $DA SAFARI_ZONE_NORTH
    &[
        e(Grass, 29, 25, 25, 20),
        e(Grass, 84, 26, 26, 20),
        e(Grass, 48, 23, 23, 15),
        e(Grass, 102, 24, 26, 20),
        e(Grass, 30, 33, 33, 10),
        e(Grass, 32, 25, 25, 5),
        e(Grass, 49, 31, 31, 5),
        e(Grass, 128, 26, 26, 4),
        e(Grass, 115, 28, 28, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 147, 15, 15, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 54, 15, 15, 25),
        e(SuperRod, 79, 15, 15, 25),
    ], // $DB SAFARI_ZONE_WEST
    &[
        e(Grass, 29, 22, 22, 20),
        e(Grass, 111, 25, 25, 20),
        e(Grass, 48, 22, 22, 15),
        e(Grass, 102, 24, 25, 20),
        e(Grass, 30, 31, 31, 10),
        e(Grass, 33, 31, 31, 5),
        e(Grass, 47, 30, 30, 5),
        e(Grass, 127, 23, 23, 4),
        e(Grass, 113, 23, 23, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 147, 15, 15, 25),
        e(SuperRod, 98, 15, 15, 25),
        e(SuperRod, 54, 15, 15, 25),
        e(SuperRod, 79, 15, 15, 25),
    ], // $DC SAFARI_ZONE_CENTER
    &[],
    &[],
    &[],
    &[],
    &[],
    &[
        e(Cave, 85, 51, 51, 20),
        e(Cave, 49, 51, 51, 20),
        e(Cave, 64, 51, 51, 15),
        e(Cave, 112, 52, 52, 10),
        e(Cave, 105, 52, 52, 10),
        e(Cave, 101, 52, 52, 10),
        e(Cave, 113, 56, 56, 5),
        e(Cave, 40, 54, 54, 5),
        e(Cave, 132, 55, 60, 5),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 80, 23, 23, 25),
        e(SuperRod, 119, 23, 23, 25),
        e(SuperRod, 99, 23, 23, 25),
        e(SuperRod, 117, 23, 23, 25),
    ], // $E2 CERULEAN_CAVE_2F
    &[
        e(Cave, 112, 55, 55, 20),
        e(Cave, 105, 55, 55, 20),
        e(Cave, 101, 55, 55, 15),
        e(Cave, 113, 64, 64, 10),
        e(Cave, 47, 64, 64, 10),
        e(Cave, 26, 64, 64, 10),
        e(Cave, 28, 57, 57, 5),
        e(Cave, 132, 63, 67, 11),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 80, 23, 23, 25),
        e(SuperRod, 119, 23, 23, 25),
        e(SuperRod, 99, 23, 23, 25),
        e(SuperRod, 117, 23, 23, 25),
    ], // $E3 CERULEAN_CAVE_B1F
    &[
        e(Cave, 42, 46, 46, 20),
        e(Cave, 97, 46, 46, 20),
        e(Cave, 82, 46, 46, 15),
        e(Cave, 85, 49, 49, 10),
        e(Cave, 49, 49, 49, 10),
        e(Cave, 28, 52, 52, 10),
        e(Cave, 64, 49, 49, 5),
        e(Cave, 47, 52, 52, 5),
        e(Cave, 26, 53, 53, 4),
        e(Cave, 132, 53, 53, 1),
        e(OldRod, 129, 5, 5, 100),
        e(GoodRod, 118, 10, 10, 50),
        e(GoodRod, 60, 10, 10, 50),
        e(SuperRod, 80, 23, 23, 25),
        e(SuperRod, 119, 23, 23, 25),
        e(SuperRod, 99, 23, 23, 25),
        e(SuperRod, 117, 23, 23, 25),
    ], // $E4 CERULEAN_CAVE_1F
    &[],
    &[],
    &[],
    &[
        e(Cave, 41, 16, 18, 50),
        e(Cave, 74, 16, 18, 26),
        e(Cave, 66, 15, 17, 15),
        e(Cave, 95, 13, 17, 9),
    ], // $E8 ROCK_TUNNEL_B1F
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
];
