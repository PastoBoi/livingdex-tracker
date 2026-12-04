# Avisos y créditos

LivingDex Tracker es un proyecto de fans, **no oficial**, sin afiliación ni respaldo de Nintendo, Creatures Inc., GAME FREAK inc. ni The Pokémon Company. Pokémon y los nombres de personajes son marcas registradas de sus respectivos dueños.

El código de este repositorio está bajo la licencia MIT (ver [LICENSE](LICENSE)). Lo que sigue **no** forma parte de esa licencia.

## Lo que el proyecto no incluye

- **No incluye ROMs, boot ROMs, partidas ni otros recursos de Nintendo** (sprites, música, logos, box art). Para jugar necesitas tu propia ROM.
- Los **sprites** se descargan cuando corre la app desde el repositorio de sprites de [PokeAPI](https://github.com/PokeAPI/sprites) y quedan en caché en tu computador; no se redistribuyen aquí. Esas imágenes son © Nintendo / Creatures / GAME FREAK.

## Datos de juego

Las tablas generadas en `crates/dex-core/src/` (`gen1/encounters_data.rs`, `gen1/encounters_yellow.rs`, `gen1/specials_data.rs`, `gen2/encounters_data.rs`, `items/items_data.rs`), las direcciones de memoria y fórmulas como la de los árboles de Headbutt (`GetTreeScore`) se obtuvieron de los proyectos de desensamblado de [pret](https://github.com/pret): `pokered`, `pokeyellow`, `pokegold` y `pokecrystal`. Gracias a sus contribuidores. Ver también el "Headbutt Grid" de tshadowknight.

## Recursos incluidos

- **Phosphor Icons** (`crates/dex-app/assets/Phosphor.ttf`): MIT, © Phosphor Icons. Copiado del crate egui-phosphor. Ver [`crates/dex-app/assets/PHOSPHOR-LICENSE.txt`](crates/dex-app/assets/PHOSPHOR-LICENSE.txt).

## Dependencias

Las dependencias de Rust (egui/eframe, el núcleo de emulación `gbc`, cpal, gilrs, rfd, ureq, image y sus dependencias) usan licencias permisivas (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, BSL-1.0, CDLA-Permissive-2.0, OFL-1.1, Ubuntu Font Licence). El ejecutable incluye también las fuentes por defecto de egui (Hack, Noto Emoji, Ubuntu Light). La lista completa y los textos de licencia están en [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md); incluye ese archivo si distribuyes el ejecutable.
