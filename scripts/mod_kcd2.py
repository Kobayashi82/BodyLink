"""Empaqueta el mod de Kingdom Come: Deliverance II y, con --instalar, lo copia a la carpeta Mods del juego.

    python scripts/mod_kcd2.py [--instalar]

El juego publicado solo lee sueltos mod.manifest y mod.cfg; lo demás tiene que ir en un .pak (un zip sin comprimir).
"""
import shutil, sys, zipfile
from pathlib import Path

raiz = Path(__file__).resolve().parent.parent
fuente = raiz / "mods" / "kcd2" / "bodylink"
salida = raiz / "bin" / "kcd2" / "bodylink"
JUEGO = Path(r"G:\Games\Steam\steamapps\common\KingdomComeDeliverance2")

if salida.exists():
    shutil.rmtree(salida)
(salida / "Data").mkdir(parents=True)
shutil.copy(fuente / "mod.manifest", salida / "mod.manifest")
with zipfile.ZipFile(salida / "Data" / "bodylink.pak", "w", zipfile.ZIP_STORED) as z:
    # Con sus carpetas, como los mods que funcionan.
    for f in sorted(fuente.rglob("*")):
        if f.name == "mod.manifest":
            continue
        nombre = f.relative_to(fuente).as_posix() + ("/" if f.is_dir() else "")
        z.write(f, nombre) if f.is_file() else z.writestr(nombre, b"")
print("Hecho:", salida)
if "--instalar" in sys.argv:
    destino = JUEGO / "Mods" / "bodylink"
    if destino.exists():
        shutil.rmtree(destino)
    shutil.copytree(salida, destino)
    print("Instalado en", destino)
