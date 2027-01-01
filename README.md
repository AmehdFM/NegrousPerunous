# NegrousPerunous

Juego de supervivencia cenital en Rust y Bevy. El prototipo 0.0.3 ofrece un perfil local, un catálogo navegable y una arena individual de práctica.

[Plan maestro](docs/planning/MASTER_PLAN.md) · [Estado y limitaciones](docs/planning/PROGRESS.md) · [Diseño](docs/diseno.html) · [Compilar Android](android/README.md)

## Probar en Linux

Usa Rust estable, un compilador C, X11 y un controlador Vulkan y la biblioteca de audio ALSA (libasound.so.2). Desde la raíz ejecuta `cargo run --locked`. Los datos del catálogo y el arte inicial van incluidos en el binario. SQLite crea el perfil en el directorio de datos de la aplicación bajo XDG_DATA_HOME o ~/.local/share.

Elige un nombre con el teclado en pantalla y guarda el perfil. En Jugar, selecciona un superviviente y pulsa Comenzar. Usa WASD para desplazarte, mantén el ratón pulsado para disparar, R para recargar y Q/E para las habilidades. En pantalla táctil usa las dos zonas circulares y los botones inferiores.

En preparación, compra armas y mejoras o prueba la ruleta. Empiezas con $1.500 y 60 de chatarra. Si todos los espacios están ocupados se sustituye el arma activa. Cambia de arma con Tab o el botón Cambiar. La ruleta equipa el premio directamente.

Para construir, selecciona la defensa y toca una posición libre del suelo. Mantén el generador operativo para alimentar las torretas y trampas. Recoge las cruces doradas para activar potenciadores. Al terminar las oleadas 3, 6 y 9 elige una mutación. El descanso individual termina al pulsar Iniciar oleada.

Usa Esc o Pausa para detener el combate individual. Al perder o ganar se registran resultados. Salir descarta la sesión. El progreso de personaje permite gastar puntos en especializaciones.

## Complejo Industrial 07

Los muros del recinto delimitan pasillos y salas laterales. Para acertar a un enemigo hace falta una línea de tiro despejada. Al colocar una defensa, revisa tanto las entradas como la cobertura de la torreta. El haz de la linterna sigue la mira y el apagón reduce la luz ambiental. Las balizas rojas permanecen encendidas.

Ajustes permite cambiar el volumen de los efectos y reducir partículas, destellos y oscilaciones. La mezcla admite ocho sonidos simultáneos. El control musical y el selector de FPS aún no modifican la reproducción ni la frecuencia real.

## Comprobar cambios

- `cargo test --locked --no-default-features` prueba el dominio y SQLite sin GPU.
- `cargo clippy --locked --no-default-features --all-targets -- -D warnings` revisa el núcleo.
- `cargo fmt --all -- --check` verifica formato.
- `cargo build --locked` compila el cliente de escritorio.
- `./scripts/android-debug.sh` genera y valida la APK ARM64 después de instalar SDK y NDK.

El catálogo se edita en data/ y se incorpora al compilar. Los cambios de perfil se versionan en migrations/. Las identidades de contenido deben permanecer estables al reordenar las listas.
