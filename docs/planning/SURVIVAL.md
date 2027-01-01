# 0.0.4 · Supervivencia continua

Pendiente de implementación sobre b72fb1d. Este plan sustituye las fichas anteriores que exigen preparación, venta directa o victoria en la oleada 10. Consultar [diseño y balance](../diseno.html). Cada agente modifica solo sus rutas. El coordinador integra los contratos y las pruebas.

## A · Simulación — src/game/session.rs, src/game/waves/, src/game/arena.rs

- [ ] Entregar la pistola inicial y sustituir la preparación por 10 s de juego activo.
- [ ] Esperar a que se agoten las apariciones y los enemigos vivos. Contar 20 s sin congelar acciones, daño ni enfriamientos.
- [ ] Continuar tras la oleada 10 con estadísticas crecientes, apariciones progresivas, límite simultáneo y jefe cada cinco oleadas. Terminar al morir el equipo.

## B · Economía — src/game/economy/, src/game/catalog/

- [ ] Retirar venta directa y armas del botín. Definir cajas por mapa y una activa con contador compartido. Resolver la última oferta antes de rotar.
- [ ] Cobrar una vez por tirada, aplicar rarezas y gestionar aceptación, rechazo y caducidad. Conservar el arma anterior hasta aceptar.
- [ ] Implementar tres niveles por arma y estaciones de munición, armadura y mejoras personales. Las mejoras personales se reinician al terminar la partida.
- [ ] Incluir munición y potenciadores temporales en el botín enemigo. Evitar cobros con reservas completas.

## C · Coordinación — src/game/models/, src/game/world/, src/game/construction/, src/game/arena/, src/game/mod.rs y tests/

- [ ] Antes de A y B, acordar estados, eventos, posiciones e interacciones validadas por distancia. Mantener la simulación independiente de la pantalla.
- [ ] Permitir construir y reparar durante el combate y las cuentas atrás. Validar espacio y chatarra al confirmar.
- [ ] Probar transición 10 a 11 sin pausa, última tirada con oferta pendiente y gasto único bajo ataque. Comprobar que el perfil SQLite conserva solo la progresión permanente.

## D · Interfaz — src/screens/ y src/presentation/ tras A, B y C

- [ ] Retirar el campamento obligatorio. Mostrar temporizador, haz de luz, coste, acción contextual y tiempo de recogida.
- [ ] Mantener movimiento y combate durante construcción, sorteos y selección de mutaciones.
- [ ] Verificar en Linux y Android que el contador avanza durante las interacciones y que se puede recibir daño al construir.
