# Estado de la primera entrega

## Prototipo 0.0.2

- El coordinador conectó el campamento, el comercio, los controles de inventario, la pausa, los efectos temporales y la economía de las diez rondas. El descanso individual espera confirmación. Los precios y recursos iniciales son provisionales.
- El subagente de catálogo implementó las defensas y el generador. El de perfil desarrolló las mutaciones y los modificadores. El de Android preparó la representación gráfica de las defensas.
- En Linux se probó el perfil anterior, la compra de una M1911 por $500, la colocación de una torreta por 45 de chatarra, el inicio de oleada y la pausa. Las pruebas simulan las bajas para comprobar las transiciones de las diez rondas. Falta medir la dificultad jugando las diez completas.
- Quedan pendientes las salas conectadas del complejo, animaciones, sonido, reanimación entre jugadores, consumibles, mejoras avanzadas de armas y LAN. La ruleta equipa automáticamente y la munición se repone entre rondas. Las mejoras de cooperación como Paramédico dependen de la futura integración de aliados.
- La ejecución 53156357463 confirmó el empaquetado Android y Linux de 0.0.1 al corregir la dependencia de platform-tools.

## Responsables y resultados de 0.0.1

- Coordinador — 00, 01A/01C, contratos y unión de la aplicación. Registro de perfil, navegación, selección, especialización, ajustes, HUD y resultados en src/screens. Escritura compartida reservada al coordinador.
- Android — 01B/01D y prototipo de presentación. Compilación y empaquetado ARM64, manifiesto, automatización y matrices de píxeles en src/presentation/art.rs.
- Perfil — 02A, 03, 10B y 11A/11B. SQLite, experiencia, especialización, lógica de habilidades y comercio.
- Catálogo — 02B a 02D, 04, 09C y arena. Validación de datos RON, aparición escalonada, combate de práctica y proyectiles ácidos. El coordinador autorizó el dibujo del ácido en screens/gameplay.rs y el módulo game/arena.rs.

## Verificación

- Compilaciones Linux y Android de depuración. La firma local es para pruebas. Quedan pendientes la instalación en un teléfono real y las mediciones de rendimiento.
- Las pruebas en tests/ cubren catálogo, perfiles, migraciones, progresión, habilidades, comercio, combate y oleadas. La práctica usa 30 pasos por segundo y hasta 25 enemigos simultáneos.
- El catálogo y los modelos incluyen el contenido previsto. El cliente de práctica utiliza una selección de armas que cambia con la oleada, una arena sin obstáculos interiores y descansos de cinco segundos.
- La experiencia es provisional. Cada 1.000 puntos se sube un nivel. Un resultado genera 20 puntos por ronda, 5 por baja, 30 por reanimación y 250 por victoria. El prototipo acredita la maestría al arma final.

## Pendiente al cierre de 0.0.1

- Terminar arte y animaciones, accesibilidad, comparación de equipo, perfiles de calidad y controles configurables. Los ajustes de audio y FPS se almacenan para su integración posterior.
- Completar el mapa, navegación, inventario, reanimación, ataques especiales y balance. Conectar compras, botín, mutaciones, potenciadores, construcción y electricidad.
- Consolidar arena y sesión autoritativa antes de añadir LAN. El contrato de sesión aún solo procesa movimiento. La opción LAN permanece desactivada.
- Audio, efectos avanzados, pruebas físicas y publicación pertenecen a hitos posteriores. No hay guardado de partidas en curso.

## Evidencia local 0.0.1

Pasaron once pruebas del núcleo, Clippy sin características gráficas y la comprobación de formato. Linux con Xvfb y Vulkan por software permitió crear perfil, navegar por el arsenal, seleccionar personaje y entrar en la arena. La pantalla inicial tras reiniciar coincidió con la del perfil guardado. En la APK se verificaron ARM64, punto de entrada nativo, alineación de 16 KiB y firma v3.
