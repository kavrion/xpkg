# xpkg - Notas de integración

Cómo encaja `xpkg` en el flujo de la distribución: lo que ya funciona de
extremo a extremo, las piezas abiertas y los acuerdos que conviene mantener
estables.

Documentos relacionados en esta carpeta:

- [01 - Overview and status](01-overview-and-status.md)
- [02 - Usage](02-usage.md)
- [03 - Architecture](03-architecture.md)

---

## Dónde está el empaquetado hoy

El endpoint nativo `.xp` es la vía activa y cada release lo regenera:

- **Endpoint nativo `.xp`** — `x-repo/scripts/build-xp.sh` construye y firma el
  conjunto actual de paquetes X/Kavrion con **xpkg** (XBUILD o PKGBUILD) y
  regenera `public/x/x86_64` (base de datos, `history.json`, `SHA256SUMS`),
  servido en `https://equislinux.github.io/x-repo/x/x86_64/` y consumido por
  `xpm`.
- **Flujo de instalación online** — los sistemas se instalan online con `xpm`
  desde el endpoint nativo; los paquetes AUR se construyen con los chroots
  limpios de `xpm build` y las transacciones pasan por `xpm` mediante
  `xpm-aur`. La integración del helper AUR se gestiona fuera de `xpkg`, en
  `xpm-aur`. El repositorio `[x]` compatible con pacman sigue disponible como
  canal de compatibilidad.

`xpkg` **no está pendiente ni fuera de alcance**: es el constructor del canal
nativo y su paridad con makepkg se cerró al revivir el endpoint (sources
locales, `nombre::URL`, expansión de variables de receta, `CARCH`/`CHOST` en
fases, reset de `$srcdir`).

## Lo que ya funciona de extremo a extremo

- `xpkg build` produce `.xp` reales; `xpkg info` y `xpkg lint` los validan.
- `xpkg repo-add` crea y mantiene bases ALPM (`.db.tar.zst` por defecto, con
  `.db.tar.gz` y `.db.tar.xz` también soportados, además del symlink/copia
  `.db` y `.files`) en layouts estáticos, incluido el de GitHub Pages.
- `xpm` sincroniza, resuelve dependencias, descarga, verifica e instala tanto
  desde el endpoint nativo como desde bases Arch sin `FILENAME` (deriva el
  nombre convencional `name-version-arch.pkg.tar.zst`).
- La suite de ciclo de vida xpkg↔xpm (`tests/e2e_xpm_lifecycle.rs`) construye
  con xpkg e instala/actualiza/elimina con xpm en un root aislado.

## Pendientes

De la `ROADMAP.md` de este repositorio (la Fase 9 está cerrada; queda la
Fase 10):

- Objetivos post-v1.0: paquetes split desde un XBUILD, compilación cruzada,
  builds en chroot limpio con namespaces, builds por lotes en orden de
  dependencias, soporte de paquetes VCS y traducciones. La integración del
  helper AUR se gestiona fuera de `xpkg`, en `xpm-aur`.

## Notas

- **Sin duplicar responsabilidades**: `xpm` y `xpkg` son binarios
  independientes que comparten un formato de paquete; mantenerlos como las dos
  herramientas complementarias (builder vs gestor) en lugar de fusionarlos.
- **Compatibilidad**: mantener la vía PKGBUILD para que cualquier receta
  estilo Arch siga construyéndose sin cambios con `xpkg build --pkgbuild`.
- **Formato en lockstep**: `.xp` == estructura ALPM (`tar.zst` con `.PKGINFO`,
  `.BUILDINFO`, `.MTREE`, `.INSTALL` opcional); cualquier cambio de formato
  debe aterrizar a la vez en ambos repos.
