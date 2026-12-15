"""Pone en Red Dead Redemption 2 el plugin de BodyLink, con Script Hook RDR2, o lo quita.

    python scripts/mod_rdr2.py --instalar     compila el plugin y copia los tres archivos junto a RDR2.exe
                                              (la primera vez, como administrador; luego ya no)
    python scripts/mod_rdr2.py --quitar       los quita (para jugar a Red Dead Online: con Script Hook, el juego se cierra)

Script Hook RDR2 (de Alexander Blade, dev-c.com) no se puede redistribuir: no va en el repo. Se baja a mano de
https://www.dev-c.com/rdr2/scripthookrdr2/ y se deja el zip en mods/rdr2/terceros.
"""
import os, subprocess, sys, zipfile
from pathlib import Path

raiz = Path(__file__).resolve().parent.parent
JUEGO = Path(r"G:\Games\Rockstar\Red Dead Redemption 2")
DE_FUERA = ["ScriptHookRDR2.dll", "dinput8.dll"]

if not (JUEGO / "RDR2.exe").exists():
    sys.exit(f"No encuentro el juego en {JUEGO}")
if "--quitar" in sys.argv:
    for n in DE_FUERA + ["BodyLink.asi"]:
        (JUEGO / n).unlink(missing_ok=True)
    print("Quitado: el juego queda como venía")
elif "--instalar" in sys.argv:
    subprocess.run(["cargo", "build", "--release", "-p", "bodylink-rdr2"], cwd=raiz, check=True)
    zips = sorted((raiz / "mods" / "rdr2" / "terceros").glob("ScriptHookRDR2_*.zip"))
    if not zips:
        sys.exit("Falta el zip de Script Hook RDR2 en mods/rdr2/terceros (ver arriba)")
    with zipfile.ZipFile(zips[-1]) as z:
        for n in DE_FUERA:
            # Ya puestos, no se tocan: sin administrador no se podría.
            if not (JUEGO / n).exists():
                (JUEGO / n).write_bytes(z.read(f"bin/{n}"))
    asi = JUEGO / "BodyLink.asi"
    asi.write_bytes((raiz / "target" / "release" / "bodylink_rdr2.dll").read_bytes())
    # La carpeta es del launcher y pide administrador: con este permiso, actualizar el plugin ya no lo pide.
    subprocess.run(["icacls", str(asi), "/grant", f"{os.environ['USERNAME']}:M"], capture_output=True)
    print("Instalado en", JUEGO, "con", zips[-1].name)
else:
    print(__doc__)
