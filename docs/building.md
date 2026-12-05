# Compilar y publicar

Cómo se compila la app, qué hacen los workflows de GitHub y los pasos para publicar una versión, desde tu Mac o con GitHub Actions. Las decisiones detrás están en D23 y D24 de [decisions.md](decisions.md).

## Compilar en tu Mac

Necesitas macOS 14.6 o posterior con Apple Silicon, Rust (stable), Node.js 22, las Xcode Command Line Tools (`xcode-select --install`) y `cmake` (`brew install cmake`), que compila whisper.cpp para los modelos Whisper (D40). No hace falta Xcode completo. Los runners de macOS de GitHub ya traen `cmake`.

> Para compilar y probar en un PC con Windows, ver [building-windows.md](building-windows.md).

```bash
npm ci
npm run tauri build -- --bundles app,dmg
```

Deja dos cosas en `src-tauri/target/release/bundle/`:

| Fichero | Para qué |
|---|---|
| `macos/meeting-notes.app` | La app, lista para abrir |
| `dmg/meeting-notes_<versión>_aarch64.dmg` | El instalable: se abre y se arrastra la app a Aplicaciones |

Para instalarla sin el `.dmg`:

```bash
ditto src-tauri/target/release/bundle/macos/meeting-notes.app /Applications/meeting-notes.app
```

### Firma y permisos

La app se firma **ad hoc** (sin certificado de Apple: `signingIdentity: "-"` en `tauri.conf.json`). Tiene dos consecuencias:

- **Permisos tras recompilar:** macOS asocia los permisos de micrófono y de audio del sistema a la firma, que cambia en cada compilación. Puede volver a pedirlos o, en el caso del audio del sistema, dejar de aplicarlos sin avisar: el medidor «Otros» se queda a cero. Se arregla en Ajustes del Sistema → Privacidad y seguridad → Grabación de pantalla y audio del sistema.
- **Apps descargadas:** una app compilada en tu Mac abre sin problemas. Una descargada de GitHub lleva la marca de cuarentena y macOS la bloquea la primera vez. Se abre con Ajustes del Sistema → Privacidad y seguridad → «Abrir igualmente», o con:

  ```bash
  xattr -dr com.apple.quarantine /Applications/meeting-notes.app
  ```

Para que no haga falta, la app tendría que estar firmada con un certificado de Developer ID y notarizada por Apple (cuenta de Apple Developer, de pago). Está en la lista de pendientes.

## Workflows de GitHub

Están en `.github/workflows/`. Compilar no publica nada; el release compila y crea un borrador.

| Workflow | Cuándo corre | Qué hace | Runner |
|---|---|---|---|
| **Tests** (`tests.yml`) | En cada push a `main` y en cada pull request, **solo si está activado** (ver abajo). Siempre que se lanza a mano o desde los otros dos | Interfaz: `tsc`, `npm test` y `npm run build`. Núcleo: `cargo test` con los avisos como errores | Linux (interfaz) y macOS (núcleo) |
| **Compilar** (`build.yml`) | A mano | Tests y `.dmg` + `.app` comprimida. Se descargan desde la ejecución durante 14 días | macOS |
| **Release** (`release.yml`) | A mano, con la versión | Comprueba la versión y el CHANGELOG, compila con el workflow anterior y crea una **release en borrador** con el tag `vX.Y.Z` | Linux + macOS |

> [!WARNING]
> Los runners de macOS arm64 de GitHub pueden no estar disponibles. En la primera prueba (4 de diciembre de 2026), el trabajo del núcleo esperó 15 minutos dos veces y GitHub lo canceló sin llegar a empezar. Por eso, de momento, las releases se hacen desde el Mac (D24).

### Activar los tests en cada push

De momento están apagados para no gastar cuota de Actions; los runners de macOS la consumen bastante más deprisa que los de Linux. Para activarlos, crea la variable del repositorio `CI_ON_PUSH` con el valor `true`:

```bash
gh variable set CI_ON_PUSH --body true
```

O en GitHub: Settings → Secrets and variables → Actions → Variables. Para apagarlos, bórrala o pon otro valor. No hace falta ningún commit.

Con los tests apagados, cada push crea una ejecución con los trabajos «omitidos», que no gasta minutos.

### Compilar desde GitHub

En la pestaña Actions → Compilar → Run workflow. O desde la terminal:

```bash
gh workflow run build.yml
```

```bash
gh run download --name meeting-notes-macos
```

## Publicar una versión

Hay dos formas de hacer la release, con el mismo resultado: una **release en borrador** en GitHub con el `.dmg` y la `.app` comprimida, que se publica a mano después de probarla.

- **Desde tu Mac** con `npm run release` (la que usamos de momento): no depende de que GitHub tenga runners de macOS libres ni gasta cuota de Actions.
- **Con GitHub Actions** (workflow Release): no necesita tu Mac, pero los runners de macOS pueden tardar en estar disponibles.

### 1. Versiones durante el desarrollo

**Cada tanda de cambios sube la versión, aunque no se publique** (D27). Así, la versión que muestra la app (abajo en la ventana) dice qué compilación tienes abierta.

- Las versiones siguen [SemVer](https://semver.org/lang/es/) y, mientras la app sea experimental, se quedan en `0.x`:
  - **Funciones nuevas o cambios visibles:** sube la segunda cifra (0.2.0 → 0.3.0).
  - **Solo correcciones:** sube la tercera (0.3.0 → 0.3.1).
- En cada tanda:
  1. Añade la sección `## [0.3.0] - AAAA-MM-DD` al principio de [CHANGELOG.md](../CHANGELOG.md) con lo que cambia para quien usa la app.
  2. Cambia la versión en los cinco ficheros donde aparece (`package.json`, `package-lock.json`, `Cargo.toml`, `Cargo.lock` y `tauri.conf.json`) y en el badge de los dos README:

     ```bash
     npm run version:set -- 0.3.0
     ```

  3. Recompila la app, haz commit y avisa de la versión nueva.

Publicar una release es otra cosa: es subir a GitHub una versión que ya existe, cuando se decide que vale la pena distribuirla. Los pasos siguientes usan la versión actual; asegúrate de que todo está en `main` y subido.

### 2a. Release desde tu Mac

```bash
npm run release -- 0.2.0
```

El script (`scripts/release.mjs`):

1. **Comprueba** que la versión coincide en todos los ficheros (y en el badge de los README) y tiene su sección en el CHANGELOG, que `gh` tiene la sesión iniciada, que no hay cambios sin commit, que estás en `main` y coincide con GitHub, y que ni el tag ni la release existen todavía.
2. **Pasa los tests** de la interfaz y del núcleo.
3. **Compila** la `.app` y el `.dmg`.
4. **Sube la release en borrador** con los dos ficheros y las notas del CHANGELOG. También los deja en `src-tauri/target/release/bundle/publicar/`.

Para probar todo sin subir nada:

```bash
npm run release -- 0.2.0 --ensayo
```

En el ensayo, las comprobaciones que fallen avisan en lugar de parar, así que sirve aunque tengas cambios sin commit.

### 2b. Release con GitHub Actions

En Actions → Release → Run workflow, con la versión `0.2.0`. O:

```bash
gh workflow run release.yml -f version=0.2.0
```

### 3. Probar y publicar

1. **Prueba el borrador.** Aparece en Releases como borrador (solo lo ven quienes tienen acceso de escritura). Instala el `.dmg` y repasa [manual-testing.md](manual-testing.md).
2. **Si va bien, publícala.** Al publicarla se crea el tag `v0.2.0` sobre el commit compilado:

   ```bash
   gh release edit v0.2.0 --draft=false
   ```

   O en GitHub: Releases → Edit → Publish release.
3. **Si no, bórrala**, arregla lo que falle (con su subida de versión, como cualquier cambio) y repite:

   ```bash
   gh release delete v0.2.0 --yes
   ```

Para ver la versión de cada fichero o comprobar que coinciden:

```bash
node scripts/version.mjs
```

```bash
node scripts/version.mjs check 0.2.0
```
