# Política de firma de código / Code signing policy

## Estado actual

Las versiones publicadas hasta hoy van **sin firma digital**. Estamos
preparando la firma gratuita para proyectos open source de
[SignPath Foundation](https://signpath.org/); mientras no esté aprobada,
Windows puede mostrar el aviso de SmartScreen («Más información» →
«Ejecutar de todas formas») y, en casos raros, Defender puede marcar el
`.exe` nuevo por heurística (falso positivo: ya pasó con la v1.1.1,
`Trojan:Win32/Bearfoos.B!ml`). Cuando la firma esté activa, el editor que
muestre Windows será **SignPath Foundation** y esta página se actualizará
para decir desde qué versión van firmados los binarios.

## Qué se firma

- Solo `Virtual Pet - By Rayas.exe`, compilado desde el código de este
  repositorio por el flujo de release de GitHub Actions
  (`.github/workflows/release.yml`) a partir de una etiqueta `v*`.
- Nunca se firman compilaciones locales ni binarios de terceros.
- El zip de la release se arma después de firmar e incluye el `.exe`
  firmado, la guía con capturas (`guia-virtual-pet.html`) y la guía
  rápida (`guia-rapida-virtual-pet.txt`), con su SHA-256 publicado.

## Roles

- Autor / committer: Leoneel Serna (dueño del repositorio).
- Revisor: Leoneel Serna.
- Aprobador de cada firma: Leoneel Serna. Cada solicitud de firma de una
  versión se aprueba a mano en SignPath antes de usar el certificado,
  revisando versión y hash del artefacto.

## Privacidad

El programa es local: sin red, sin cuentas y sin telemetría. Detalle en
[PRIVACY.md](PRIVACY.md).

---

Free code signing provided by [SignPath.io](https://about.signpath.io/),
certificate by [SignPath Foundation](https://signpath.org/).
