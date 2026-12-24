# Velin Mouse

Control del mouse con el teclado, a una mano, para Windows. Rust + Win32, sin dependencias externas.

## Atajos globales
| Atajo | Acción |
|---|---|
| Ctrl+1 | Modo izquierdo |
| Ctrl+2 | Modo derecho |
| Ctrl+0 | Desactivar, o reactivar el último modo (al iniciar, el izquierdo) |
| Ctrl+3 | Configuración |

## Distribuciones
| Acción | Izquierda | Derecha |
|---|---|---|
| Mover (arriba, izq., abajo, der.) | W A S D | I J K L |
| Clic izquierdo / derecho | Q / E | U / O |
| Doble clic / arrastrar (alternar) | R / F | Y / H |
| Rueda arriba / abajo | T / G | N / M |
| Precisión (mantener) | Mayús | Mayús |

**Modo momentáneo:** mantenga Espacio un instante y use las teclas del último modo; al soltar, vuelve a escribir. Un toque corto escribe un espacio.
**Cuadrícula 3×3:** tras la tecla de salto, Q W E / A S D / Z X C (izquierda) o U I O / J K L / M , . (derecha).
| Clic central | X | 8 |
| Rueda izquierda / derecha (Vista+) | Z / C | , / . |
| Salto por mitades | V | P |

**Salto:** pulse la tecla y use las direcciones para quedarse cada vez con una mitad de la pantalla. Un clic o la misma tecla lo termina.

Mantener la tecla de clic y mover también arrastra.

## Configuración
Tres pestañas (General, Mano izquierda, Mano derecha), que se cambian con Tab. Flechas arriba/abajo para elegir, izquierda/derecha para ajustar, Enter para cambiar una tecla o activar, Esc para ocultar.
En el primer inicio se abre sola. La opción *Salir* está al final de la pestaña General.
Se guarda en `%APPDATA%\VelinMouse.ini`.

## Administrador
*Iniciar como administrador* permite controlar ventanas elevadas. Junto con *Iniciar con Windows* crea una tarea programada llamada `VelinMouse` (Vista+).
Por seguridad, en ese caso conviene dejar el `.exe` en `Program Files`: otro programa no podrá reemplazarlo y heredar los permisos.

## Instalar
`velin-mouse-setup.exe` instala en `Program Files`, con acceso en el menú Inicio. Se desinstala desde el panel de Windows.
`velin-mouse.exe` sigue funcionando como versión portátil. Son el mismo programa: el nombre decide el modo.

## Más funciones
- **Ctrl+4** pausa o reanuda Velin Mouse en el programa que está delante.
- En modo mouse, **1, 2, 3** van a posiciones guardadas; con Precisión (Mayús) mantenida, las guardan.
- **Tab** pasa al siguiente monitor.

## Idioma
Español o inglés. Se toma el de Windows y se cambia en *Extras*.

## Compilar
Ver [docs/compilar.md](docs/compilar.md).

## Limitaciones
- Mientras un modo está activo, sus teclas no escriben.
- Los atajos globales reemplazan los de otras apps (p. ej. Ctrl+1 para pestañas del navegador).
- Sin ejecutar como administrador, no controla ventanas elevadas. Tampoco actúa en la pantalla UAC ni de bloqueo.

Licencia MIT.

Fuentes Cinzel y MedievalSharp bajo SIL Open Font License; ver `assets/`. `title.ttf` es Cinzel Bold recortada; `body.ttf` es un recorte de MedievalSharp renombrado "Velin Sharp", como exige su nombre reservado.

[English](README.en.md)
