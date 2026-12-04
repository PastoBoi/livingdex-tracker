# LivingDex Tracker

App de escritorio en Rust que lee tus partidas de Pokémon (`.sav`) y te muestra qué te falta para completar la **Living Dex**: qué especies tienes, cuáles solo registraste en la Pokédex, cuáles te faltan y dónde capturarlas. También puede **jugar** el juego en la misma ventana, con tu propia ROM y un panel tipo **DexNav** que muestra en vivo qué Pokémon hay en la zona donde estás y cuáles te faltan.

> Proyecto de fans, no oficial. **No incluye ROMs ni partidas**: para jugar necesitas tu propia copia del juego. Ver [NOTICE.md](NOTICE.md).

## Juegos soportados

| Generación | Juegos | Ver partida | Jugar |
|---|---|---|---|
| Gen 1 | Rojo / Azul / Amarillo (versiones internacionales) | Sí | Sí |
| Gen 2 | Oro / Plata / Cristal (versiones internacionales) | Sí | Sí |
| Gen 1 Japón | Rojo / Verde / Azul japoneses | No | No |

Partidas aceptadas: archivos `.sav` estándar de 32 KB (mGBA, BGB, VBA-M, SameBoy o dumps de cartucho). Los `.srm` de RetroArch todavía no son compatibles.

## Requisitos

- **Rust** (versión estable). Instálalo desde [rustup.rs](https://rustup.rs).
- Probado en **Windows**.

## Instalar y ejecutar

```bash
git clone https://github.com/PastoBoi/livingdex-tracker.git
cd livingdex-tracker
cargo run --release --bin livingdex
```

La primera compilación tarda varios minutos. El ejecutable queda en `target/release/livingdex.exe` y desde ahí lo puedes abrir directamente las veces siguientes.

## Cómo usarlo

### Solo ver una partida (sin ROM)

1. En la pantalla de **Inicio**, haz clic en **"Solo ver un .sav →"**.
2. Abre tu archivo `.sav` con **"Abrir .sav…"** o arrástralo a la ventana.
3. Revisa tu progreso en las pestañas:
   - **Lista**: todas las especies con su estado y una línea **"Dónde"** que indica el mejor lugar para capturarla. Haz clic en una para ver su ficha.
   - **Cajas**: vista tipo PC de 5×4, como en el juego.
   - **Mapa**: Kanto (y Johto en Gen 2) por zonas: verde = completa, ámbar = te falta algo, gris = no hay nada que buscar.

La app solo **lee** ese `.sav`; nunca lo modifica.

### Jugar con tu ROM

1. En **Inicio**, presiona **"Elegir carpeta"** y selecciona la carpeta donde tienes tus ROMs (`.gb` / `.gbc`). La app reconoce el juego por el contenido del archivo, no por su nombre. Las subcarpetas no se revisan.
2. Elige el juego y presiona **"Jugar"**.
3. En la pestaña **Jugar** ves el juego a la izquierda y el **DexNav** a la derecha: la zona actual, los Pokémon por método (hierba, surf, cañas…) y cuáles ya tienes. Las pestañas Lista, Cajas y Mapa se actualizan en vivo mientras juegas.

### Partidas

Cada juego puede tener varias partidas. Las administras con el selector **"Partida"** en Inicio:

- **Principal** se crea a partir del `.sav` que está junto a tu ROM. **Ojo:** cada vez que guardas en el juego, la app también actualiza ese `.sav`. La primera vez deja un respaldo del original como `<rom>.sav.livingdex.bak`.
- **Nueva partida** empieza desde cero.
- **Importar .sav…** copia un `.sav` existente. El original no se modifica.

Las partidas se guardan en la carpeta de datos de la app (en Windows, dentro de `%APPDATA%`), no en la carpeta del proyecto.

### Controles

| Acción | Teclado | Control |
|---|---|---|
| Moverse | Flechas | Cruceta o stick izquierdo |
| A | X | Este (B en Xbox, ○ en PlayStation) |
| B | Z | Sur (A en Xbox, ✕ en PlayStation) |
| Start | Enter | Start |
| Select | Retroceso | Select |
| Avance rápido | Tab (mantener) | RT / R2 |

Puedes cambiar cualquier tecla o botón en **"⚙ Controles"**. Ahí también eliges la velocidad del avance rápido (×2, ×3, ×4 u ×8).

### Extras de la pestaña Jugar

- **Trucos**: 99 Caramelos raros o dinero al máximo. Se mantienen si guardas en el juego.
- **Reloj** (solo Gen 2): cambia el día y la hora del juego (mañana, día o noche) sin tener que esperar.
- **Árboles** (solo Gen 2): marca qué árboles de Golpe Cabeza son raros (★) para tu ID de entrenador.

## Para desarrolladores

```bash
cargo test -p dex-core                                  # tests (usan partidas sintéticas)
cargo run -p dex-core --example dump -- partida.sav     # resumen de una partida por consola
```

- `crates/dex-core`: lectura de partidas, modelo de seguimiento y datos de encuentros. No depende de la interfaz.
- `crates/dex-app`: la app de escritorio (eframe/egui) y el emulador (crate `gbc`).

## Licencia

[MIT](LICENSE). Las licencias de terceros están en [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) y los créditos y avisos en [NOTICE.md](NOTICE.md).
