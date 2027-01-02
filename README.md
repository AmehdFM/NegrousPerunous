# NegrousPerunous

Juego de supervivencia cenital en Rust y Bevy. El prototipo 0.0.11 ofrece un perfil local, un catálogo navegable y supervivencia individual con oleadas infinitas.

En la selección de personaje, pulsa Dificultad y Modificador para cambiar las reglas antes de entrar. Cada oleada par trae un evento de hasta 15 segundos. La cuenta atrás entre oleadas permite seguir jugando.

[Plan previo a LAN](docs/planning/ROADMAP.md) · [Mecánicas](docs/planning/MECHANICS.md) · [Plan maestro](docs/planning/MASTER_PLAN.md) · [Estado y limitaciones](docs/planning/PROGRESS.md) · [Diseño](docs/diseno.html) · [Compilar Android](android/README.md)

## Probar en Linux

Usa Rust estable, un compilador C, X11 y un controlador Vulkan y la biblioteca de audio ALSA (libasound.so.2). Desde la raíz ejecuta `cargo run --locked`. Los datos del catálogo y el arte inicial van incluidos en el binario. SQLite crea el perfil en el directorio de datos de la aplicación bajo XDG_DATA_HOME o ~/.local/share.

Elige un nombre con el teclado en pantalla y guarda el perfil. En Jugar, selecciona un superviviente y pulsa Comenzar. Usa WASD para desplazarte, mantén el ratón pulsado para disparar, R para recargar y Q/E para las habilidades. En pantalla táctil usa las dos zonas circulares y los botones inferiores.

Comienzas con una Glock 17, $1.500 y 60 de chatarra. La primera horda llega en 10 segundos. Después de cada oleada tienes 20 segundos para reorganizarte. El combate sigue activo al usar los menús de campo. Cada tres oleadas puedes elegir una mutación y cada cinco aparece un jefe.

Busca el haz dorado de la ruleta. Acércate y toca el botón contextual para gastar $950. Tras 3 segundos podrás aceptar o rechazar el premio durante 10 segundos. Cuando se llenen los espacios, aceptar sustituye el arma activa. Cambia de arma con Tab o Cambiar. La caja rota tras 5 a 10 sorteos.

La máquina III repone la reserva por $250. Los cartuchos verdes que dejan los enemigos aportan un cargador a la reserva. Las cruces doradas activan potenciadores. A vende armadura por $500, P ofrece mejoras personales durante la partida y + mejora el arma equipada hasta tres veces.

Pulsa Construir, usa las flechas y apunta hacia un espacio libre. El marco indica la posición que ocupará la defensa. Confirma pulsando su nombre. El verde indica una posición válida. Usa Girar para orientar la defensa. Al acercarte, puedes reparar, mejorar hasta nivel 3 o desmontar para recuperar la mitad de la inversión. El generador central es fijo. Cada sector necesita su propio generador para alimentar sus dispositivos eléctricos. Recarga hasta un minuto de combustible por 6 de chatarra.

Estira el control izquierdo para correr y pulsa Esquivar para salir de un cerco. En Linux usa Mayús izquierda y C. La barra sobre Esquivar indica la energía disponible. Suelta el control para recuperarla. La Guía de campo está disponible desde el menú y la pausa.

Busca barriles rojos al oeste del centro. Pueden detonar en cadena y dañarte. Las rejillas de vapor y los pinchos avisan en ámbar antes de activarse. El aceite ralentiza a ambos bandos. Al norte puedes abrir un atajo por $350 y un depósito por $700. Hay una reserva oculta al sur.

Usa Esc o Pausa para detener el combate individual. Al morir se registran resultados. Salir descarta la sesión. El progreso de personaje permite gastar puntos en especializaciones.

## Estados y habilidades

A la derecha se muestran el efecto, los segundos restantes y las acumulaciones. Las marcas bajo cada enemigo indican hasta tres efectos simultáneos.

| Efecto | Cómo aparece | Resultado |
| --- | --- | --- |
| Sangrado | Golpes cuerpo a cuerpo, críticos o acechadores | 5 PV por segundo y carga |
| Quemadura | Cerca del centro de una explosión o por un explosivo | 6 PV por segundo y carga |
| Veneno | Ácido, granada química o nube del Científico | 4 PV por segundo y carga |
| Congelación | Potenciador de hielo | Inmoviliza dos segundos a los enemigos presentes que sean vulnerables |
| Electrocución | Trampa eléctrica | Reduce la velocidad un 25 % y causa 3 PV por segundo y carga |
| Aturdimiento | Embestida del Berserker | Interrumpe las acciones del enemigo durante medio segundo |
| Ralentización | Reptante o nube del Científico | Reduce la velocidad un 40 % |

Los efectos periódicos admiten hasta tres cargas. Reaplicarlos conserva el momento del siguiente pulso. El hielo y el fuego se anulan entre sí y la electrocución causa el doble de daño sobre objetivos congelados. Los jefes resisten congelación y aturdimiento, los escupidores son inmunes al veneno y el zombi blindado al sangrado.

La curación del Médico limpia efectos negativos. El Ingeniero despliega una torreta fija durante 12 segundos y su definitiva activa un dron que lo sigue durante 20 segundos.

## Equipo rápido

Pulsa Equipo en el margen izquierdo o B. Selecciona Granada, apunta con el control derecho y confirma con Lanzar. G prepara y confirma el lanzamiento en dos pulsaciones. El trazado dorado indica el recorrido y el punto de detonación tras 1,5 segundos. Puedes cancelar sin gastar la granada. El juego sigue activo.

Empiezas con dos granadas, un botiquín (H, hasta 50 PV) y una placa (V, hasta 40 de armadura). Al pasar de oleada recibes una granada y, según la oleada que empieza, una placa en las pares o un botiquín en las impares. Caben tres granadas y dos unidades de cada consumible.

El M79 dispara un proyectil que explota al chocar o agotar su alcance. Las granadas de mano rebotan contra los muros. Las explosiones dañan y empujan a los enemigos con intensidad decreciente según la distancia. El jugador no recibe daño propio.

## Complejo Industrial 07

La cámara sigue al personaje hasta el perímetro. El minimapa de la izquierda marca en blanco tu sector y en dorado la ruleta activa. Si sales de su campo de visión, sigue el signo de interrogación hacia la caja. Cada sector nuevo entrega $250 y 10 de chatarra una vez por partida.

| Oeste | Centro | Este |
| --- | --- | --- |
| A1 Criogenia | A2 Carga | A3 Fundición |
| B1 Química | B2 Central | B3 Turbinas |
| C1 Enfermería | C2 Depósito | C3 Laboratorio |

La primera ruleta aparece en Central. Hay dos ubicaciones en ese sector y una en cada esquina del complejo. Las estaciones iniciales siguen en Central. Busca munición adicional en Química y Turbinas, armadura en Carga, mejoras personales en Depósito y bancos de armas en Enfermería y Fundición.

Los muros del recinto delimitan pasillos y salas laterales. Para acertar a un enemigo hace falta una línea de tiro despejada. Al colocar una defensa, revisa tanto las entradas como la cobertura de la torreta. El haz de la linterna sigue la mira y el apagón reduce la luz ambiental. Las balizas rojas permanecen encendidas.

## Combate y controles

Las ráfagas acumulan retroceso. Deja de disparar brevemente para recuperar precisión. Un número dorado con signo de exclamación indica un crítico. La barra turquesa bajo el personaje muestra la recarga. Al ver un círculo naranja o rojo sal de la zona antes del impacto.

A partir de la cuarta oleada pueden aparecer enemigos de élite. Los veloces se mueven un 30 % más rápido, los blindados tienen el doble de vida y los brutales infligen un 50 % más de daño, redondeado hacia arriba.

Los controles dinámicos toman como centro el primer contacto en cada zona inferior lateral. Arrastra el pulgar izquierdo para moverte y el derecho para apuntar y disparar. En Ajustes puedes elegir controles fijos, posición, tamaño y sensibilidad. Pulsa Guardar para conservar los cambios.

Ajustes también permite mostrar los FPS, ocultar el daño flotante, cambiar el volumen de los efectos y reducir partículas, destellos y oscilaciones. La calidad regula el número de partículas y marcas en el suelo. La mezcla admite ocho sonidos simultáneos. La música procedural cambia con la presión de la horda. Música y efectos tienen controles de volumen separados. El selector de FPS todavía no impone un límite real.

## Comprobar cambios

- `cargo test --locked --no-default-features` prueba el dominio y SQLite sin GPU.
- `cargo clippy --locked --no-default-features --all-targets -- -D warnings` revisa el núcleo.
- `cargo fmt --all -- --check` verifica formato.
- `cargo build --locked` compila el cliente de escritorio.
- `./scripts/android-debug.sh` genera y valida la APK ARM64 después de instalar SDK y NDK.

El catálogo se edita en data/ y se incorpora al compilar. Los cambios de perfil se versionan en migrations/. Las identidades de contenido deben permanecer estables al reordenar las listas.
