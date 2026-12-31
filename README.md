# Virtual Pet - By Rayas 🐾

Una mascota de escritorio para Windows, en Rust, que **creas tú**: no trae
mascota por defecto ni hojas embebidas. Tú le pones tu nombre, el nombre de
tu mascota y una descripción breve; el programa te genera un prompt listo
para copiar, creas tu plantilla con tu generador de imágenes favorito, la
subes, ves la vista previa animada y ¡nace tu mascota!

![Tu mascota ya viva en el escritorio](docs/capturas/06-mascota-en-escritorio.png)

## Descargar

Baja el zip de la última versión desde la sección **Releases** de este
repositorio, descomprímelo y abre `Virtual Pet - By Rayas.exe`. El zip
trae solo el .exe; la guía con capturas vive en este repositorio
([docs/guia.md](docs/guia.md)).

> **Aviso de Windows (mientras no haya firma):** el programa todavía no
> lleva firma digital, así que la primera vez puede salir el aviso azul de
> SmartScreen («Windows protegió tu PC»): pulsa «Más información» →
> «Ejecutar de todas formas». En casos raros, Defender puede marcar un
> `.exe` recién compilado por heurística (falso positivo; pasó con la
> v1.1.1). Estamos preparando la firma gratuita para open source de
> SignPath Foundation; ver [CODE_SIGNING.md](CODE_SIGNING.md).

## Cómo funciona

1. Al abrirlo por primera vez corre un asistente de 5 pasos: cómo quieres
   que te llame tu mascota, el nombre de la mascota y una descripción
   breve de cómo la visualizas.
2. Con esa descripción genera un **prompt listo para copiar** (botón
   «Copiar prompt» y guardado como `prompt.txt`) para crear la plantilla:
   hoja 8×8 (por ejemplo 2048×2048, fondo transparente) con las filas
   idle, caminar, correr, trepar, caer, dormir, caja y escribir.
3. El programa **espera guardando todo** hasta que subas tu plantilla. Si
   lo cierras a medias, al volver retoma el asistente donde quedó. Sin
   plantilla no aparece ninguna mascota.
4. Al subir la plantilla se valida que sea hoja 8×8, se muestra una
   **vista previa animada** de las 8 filas y solo nace la mascota si la
   aceptas.
5. Ya viva: escribe cuando tecleas un mensaje, duerme tras 1 minuto sin
   mouse ni teclado, se marea si sacudes el mouse, se asusta con clics
   seguidos, siempre al frente sin robar foco y con su globito de frases
   que la sigue. Las frases usan tu nombre y el de tu mascota
   (`{usuario}` / `{mascota}` en `frases.txt`).

| Paso 1: tu nombre | Paso 4: el prompt | Paso 5: vista previa |
| --- | --- | --- |
| ![Paso 1](docs/capturas/01-paso1-tu-nombre.png) | ![Paso 4](docs/capturas/04-paso4-prompt.png) | ![Paso 5](docs/capturas/05-paso5-vista-previa.png) |

La guía completa paso a paso, con capturas, está en
[docs/guia.md](docs/guia.md).

## Estilos y temáticas

Menú → Estilos y temáticas: las 16 fechas del año (Año Nuevo, Reyes, San
Valentín, San Patricio, Primavera, Día del Niño, Star Wars, Día de las
Madres, Día del Padre, Verano, Independencia USA, Independencia de
México, Halloween, Día de Muertos, Revolución y Navidad), cada una con su
prompt generado desde tu descripción más el outfit de la fecha, botón
para copiarlo y para subir su plantilla, estado «○ Sin plantilla» /
«✓ Lista» y vista previa. Se ponen solas 2 días antes, el día y 1 después
**solo si ya subiste esa plantilla**; interruptor «Temáticas automáticas»
para apagarlo. También puedes crear **temáticas personalizadas** (nombre,
fecha y descripción extra).

![Ventana de temáticas](docs/capturas/08-tematicas.png)

## Menú y atajos

Clic derecho sobre tu mascota: menú compacto en 4 grupos — Mascota /
Estilos y temáticas / Herramientas / Ajustes — más Pausar/Reanudar y
Salir, solo texto con marcas ✓/○. Herramientas trae Pomodoro,
recordatorios, notas rápidas, contador de agua, lanzador, modo enfoque,
juego «Atrapa a la mascota» y estadísticas del día. Las ventanas siguen
el modo oscuro de Windows, con paleta crema/mezclilla/ámbar.

- `Ctrl + Alt + R` — llamar a la mascota junto al cursor
- `Ctrl + Alt + H` — esconder / mostrar
- `Ctrl + Alt + P` — pausar / reanudar

![Menú de clic derecho](docs/capturas/07-menu-clic-derecho.png)

## Tus datos

Todo vive en `%APPDATA%\VirtualPetByRayas\` (config, `perfil.txt`,
`prompt.txt`, `frases.txt`, tu plantilla y temáticas), una mascota por
máquina. Sin cuentas y sin telemetría; solo cuenta tus pulsaciones
para animar el «escribir», nunca guarda qué tecla fue. Detalle en
[PRIVACY.md](PRIVACY.md). Para empezar de cero, cierra el programa y
borra esa carpeta.

## Actualizaciones

Al abrir, el programa revisa en GitHub Releases si hay versión nueva
y te avisa con su globito; también puedes buscarla en menú → Ajustes
→ «Buscar actualización…». Si aceptas, baja solo el zip oficial,
verifica su SHA-256 publicado, reemplaza solo el .exe y se reabre;
tu mascota y tus datos no se tocan. La guía no viaja en el zip.
Puedes apagar la revisión automática en Ajustes → «Revisar
actualizaciones solo». Es la única conexión que hace el programa,
sin enviar datos tuyos.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/),
certificate by [SignPath Foundation](https://signpath.org/) — en trámite;
mientras tanto las releases van sin firmar. Qué se firma, quién aprueba
cada versión y cómo se verifica: [CODE_SIGNING.md](CODE_SIGNING.md).

## Compilar desde el código

Rust estable, target Windows x64:

```sh
cargo test
cargo build --release --target x86_64-pc-windows-msvc
```

En Linux se puede cruzar con `cargo xwin build --release --target
x86_64-pc-windows-msvc`. Los documentos del proyecto (producto, diseño,
arquitectura, seguridad, pruebas) viven en [`docs/`](docs/).

## Licencia

[MIT](LICENSE). By Rayas 👑
