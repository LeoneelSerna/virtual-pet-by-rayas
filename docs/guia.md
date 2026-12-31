# Guía de Virtual Pet - By Rayas

<!-- Capturas recapturadas con la v1.1.2 en Wine el 2026-12-30,
     ya validada por Leoneel en su Windows real. -->

Guía paso a paso para crear tu mascota de escritorio en Windows. Sin mascota
por defecto: la creas tú, en tu máquina. La versión para mostrar y compartir
es `guia-virtual-pet.html` en la raíz del proyecto (autocontenida, con las
capturas embebidas); esta es la misma guía en Markdown.

## Antes de abrirlo: el aviso de Windows

El programa no lleva firma digital, así que la primera vez Windows puede
mostrar el aviso azul de SmartScreen («Windows protegió tu PC»). Es normal:
pulsa «Más información» y luego «Ejecutar de todas formas». Descomprime el
zip y abre `Virtual Pet - By Rayas.exe`.

## Paso 1 de 5 — Tu nombre

El asistente pregunta cómo quieres que te llame tu mascota.

![Paso 1: el asistente pide tu nombre](capturas/01-paso1-tu-nombre.png)

## Paso 2 de 5 — El nombre de tu mascota

Ese nombre sale en el menú y en sus globitos de frases.

![Paso 2: el nombre de tu mascota](capturas/02-paso2-nombre-mascota.png)

## Paso 3 de 5 — Describe a tu mascota

Qué es, colores, ropa, accesorios y personalidad, en breve.

![Paso 3: descripción breve de la mascota](capturas/03-paso3-descripcion.png)

## Paso 4 de 5 — El prompt y tu plantilla

Copia el prompt generado (también queda en `prompt.txt`), pégalo en tu
generador de imágenes y crea la hoja 8×8. Luego pulsa «Subir plantilla…».
Si cierras a medias, guarda todo y retoma donde quedaste.

![Paso 4: prompt generado](capturas/04-paso4-prompt.png)

## Paso 5 de 5 — Vista previa y nacimiento

Ves las 8 filas animadas; si te late, «¡Que nazca mi mascota!».

![Paso 5: vista previa animada](capturas/05-paso5-vista-previa.png)

![Tu mascota ya viva en el escritorio](capturas/06-mascota-en-escritorio.png)

## El menú: clic derecho sobre tu mascota

Cuatro grupos: Mascota, Estilos y temáticas, Herramientas y Ajustes, más
Pausar/Reanudar y Salir.

![Menú de clic derecho en 4 grupos](capturas/07-menu-clic-derecho.png)

## Temáticas del año

Las 16 fechas, cada una con su prompt según tu descripción; se pone sola
(2 días antes, el día y 1 después) solo si ya subiste su plantilla. También
hay temática personalizada.

![Ventana de estilos y temáticas](capturas/08-tematicas.png)

## Atajos y modo oscuro

- Ctrl + Alt + R — llamar a tu mascota junto al cursor
- Ctrl + Alt + H — esconder / mostrar
- Ctrl + Alt + P — pausar / reanudar

Las ventanas siguen el modo oscuro de Windows.

![El asistente en modo oscuro](capturas/09-modo-oscuro.png)

## Dónde se guarda todo

En `%APPDATA%\VirtualPetByRayas\` (perfil, `prompt.txt`, `frases.txt` y tus
plantillas). Sin cuentas ni telemetría. Para empezar de cero, cierra el
programa y borra esa carpeta.

## Actualizaciones

Al abrir revisa en GitHub si hay versión nueva y avisa con su globito;
también en menú → Ajustes → «Buscar actualización…». Si aceptas, baja
solo el zip oficial, verifica su huella y reemplaza solo el .exe; tu
mascota y tus datos no se tocan. Puedes apagar la revisión automática
en Ajustes → «Revisar actualizaciones solo».
