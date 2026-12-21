# Files RSDev (`files-rsdev`)

Gestor de archivos para el escritorio COSMIC, desarrollado como fork independiente de [COSMIC Files](https://github.com/pop-os/cosmic-files). No es un proyecto oficial de System76 ni del equipo de COSMIC.

## Base de partida

- Repositorio upstream: [pop-os/cosmic-files](https://github.com/pop-os/cosmic-files)
- Versión base: `1.12.0` (`master`, commit `6f249f9`)
- Licencia: GPL-3.0-only
- El código original y sus derechos de autor pertenecen a System76 y a los colaboradores de COSMIC Files.

## Funcionalidades incorporadas

- Abrir una carpeta como administrador mediante polkit.
- Barra de direcciones editable, con validación de rutas y permisos.
- Botón para subir un nivel en la barra de navegación y atajo `Alt+Arriba`.
- Entrada fija «Sistema de archivos» (`/`) en el panel lateral, siempre disponible y sin posibilidad de eliminarla por accidente.
- Iconos Eleven integrados en el panel central sin sustituir los iconos del sistema.
- Selector de tema claro/oscuro persistente entre sesiones.
- Aplicación paralela `files-rsdev`, con App ID `com.rsdev.FilesRsdev`, icono, diálogo y binarios propios. No reemplaza ni modifica la instalación de `cosmic-files`.
- Nuevas cadenas de interfaz localizadas en español e inglés.

## Compilación

```sh
git clone git@github.com:Robertosinguri/files-rsdev.git
cd files-rsdev
cargo build --release
./target/release/files-rsdev
```

## Paquete Debian

El paquete se genera con el flujo de empaquetado incluido en `debian/` y se instala sin reemplazar a `cosmic-files`:

```sh
sudo apt install --reinstall ./files-rsdev_1.12.0_amd64.deb
```

El artefacto `.deb` no se almacena en el repositorio Git.

## Repositorio

[https://github.com/Robertosinguri/files-rsdev](https://github.com/Robertosinguri/files-rsdev)

## Licencia

Este proyecto se distribuye bajo [GPLv3](LICENSE), manteniendo la licencia y la atribución del proyecto original COSMIC Files.
