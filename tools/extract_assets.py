"""
Build the game asset packs that mctext embeds.

Each pack is a zip laid out like a resource pack (assets/<namespace>/...), holding
only the files mctext reads: font definitions, the textures they reference, the
unifont archives and the English translations. The main unifont archive is a
pack of its own, shared by the modern font and the legacy font's fallback. Zips are written deterministically so regenerating them
with unchanged inputs leaves git clean.

Usage:
    python extract_assets.py                 # latest release + legacy 1.8.9
    python extract_assets.py --version 26.3  # pin the modern version
"""

import argparse
import io
import json
import urllib.request
import zipfile
from pathlib import Path

SCRIPT_DIR = Path(__file__).parent
ASSETS_DIR = SCRIPT_DIR.parent / "crates" / "mctext" / "assets"
CACHE_DIR = SCRIPT_DIR / ".cache"

MANIFEST_URL = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
RESOURCES_URL = "https://resources.download.minecraft.net"
LEGACY_VERSION = "1.8.9"
MODERN_FONTS = ["default", "alt", "illageralt", "uniform"]
SPRITE_ATLASES = ["blocks", "items"]
PLAYER_SKINS_FOLDER = "assets/minecraft/textures/entity/player/"
LANGUAGE_FILE = "minecraft/lang/en_us.json"
SHARED_UNIFONT = "minecraft:font/unifont.zip"
ZIP_TIMESTAMP = (1980, 1, 1, 0, 0, 0)


def fetch(url: str, cache_name: str) -> bytes:
    cached = CACHE_DIR / cache_name
    if cached.exists():
        return cached.read_bytes()
    print(f"  downloading {cache_name}")
    data = urllib.request.urlopen(url).read()
    cached.parent.mkdir(parents=True, exist_ok=True)
    cached.write_bytes(data)
    return data


class GameVersion:
    def __init__(self, version: str | None):
        manifest = json.loads(urllib.request.urlopen(MANIFEST_URL).read())
        self.id = version or manifest["latest"]["release"]
        entry = next(v for v in manifest["versions"] if v["id"] == self.id)
        self.meta = json.loads(fetch(entry["url"], f"{self.id}/version.json"))
        jar = fetch(self.meta["downloads"]["client"]["url"], f"{self.id}/client.jar")
        self.jar = zipfile.ZipFile(io.BytesIO(jar))
        index_url = self.meta["assetIndex"]["url"]
        self.index = json.loads(fetch(index_url, f"{self.id}/assets.json"))["objects"]

    def read(self, path: str) -> bytes | None:
        jar_path = f"assets/{path}"
        if jar_path in self.jar.namelist():
            data = self.jar.read(jar_path)
            if not path.endswith(".json") or json.loads(data).get("providers") != []:
                return data
        asset = self.index.get(path)
        if asset is None:
            return None
        digest = asset["hash"]
        return fetch(f"{RESOURCES_URL}/{digest[:2]}/{digest}", f"objects/{digest}")


class Pack:
    def __init__(self):
        self.files: dict[str, bytes] = {}

    def add(self, path: str, data: bytes):
        self.files[f"assets/{path}"] = data

    def write(self, destination: Path):
        buffer = io.BytesIO()
        with zipfile.ZipFile(buffer, "w") as archive:
            for name in sorted(self.files):
                info = zipfile.ZipInfo(name, ZIP_TIMESTAMP)
                info.compress_type = compression_for(name)
                info.external_attr = 0o644 << 16
                archive.writestr(info, self.files[name])
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(buffer.getvalue())
        print(f"  wrote {destination.name}: {len(self.files)} files, {len(buffer.getvalue()):,} bytes")


def compression_for(name: str) -> int:
    already_compressed = name.endswith((".png", ".zip"))
    return zipfile.ZIP_STORED if already_compressed else zipfile.ZIP_DEFLATED


def resource_path(resource_id: str, folder: str, suffix: str = "") -> str:
    namespace, path = resource_id.split(":", 1) if ":" in resource_id else ("minecraft", resource_id)
    return f"{namespace}/{folder}/{path}{suffix}"


def build_modern(game: GameVersion, unifont: Pack) -> Pack:
    pack = Pack()
    pending = [f"minecraft:{name}" for name in MODERN_FONTS]
    seen = set()
    while pending:
        font_id = pending.pop()
        if font_id in seen:
            continue
        seen.add(font_id)
        path = resource_path(font_id, "font", ".json")
        definition = game.read(path)
        pack.add(path, definition)
        for provider in json.loads(definition)["providers"]:
            add_provider_files(game, pack, unifont, provider, pending)
    return pack


def add_provider_files(game: GameVersion, pack: Pack, unifont: Pack, provider: dict, pending: list):
    kind = provider["type"]
    if kind == "reference":
        pending.append(provider["id"])
    elif kind == "bitmap":
        path = resource_path(provider["file"], "textures")
        pack.add(path, game.read(path))
    elif kind == "unihex":
        namespace, path = provider["hex_file"].split(":", 1)
        full_path = f"{namespace}/{path}"
        destination = unifont if provider["hex_file"] == SHARED_UNIFONT else pack
        destination.add(full_path, game.read(full_path))


def build_sprites(game: GameVersion) -> Pack:
    pack = Pack()
    for atlas in SPRITE_ATLASES:
        path = f"minecraft/atlases/{atlas}.json"
        definition = game.read(path)
        pack.add(path, definition)
        for source in json.loads(definition)["sources"]:
            for texture in atlas_textures(game, source):
                pack.add(texture, game.read(texture))
                metadata = game.read(f"{texture}.mcmeta")
                if metadata is not None:
                    pack.add(f"{texture}.mcmeta", metadata)
    for name in game.jar.namelist():
        if name.startswith(PLAYER_SKINS_FOLDER) and name.endswith(".png"):
            pack.add(name.removeprefix("assets/"), game.jar.read(name))
    return pack


def atlas_textures(game: GameVersion, source: dict) -> list[str]:
    kind = source["type"].removeprefix("minecraft:")
    if kind == "directory":
        folder = f"assets/minecraft/textures/{source['source']}/"
        return [
            name.removeprefix("assets/")
            for name in game.jar.namelist()
            if name.startswith(folder) and name.endswith(".png")
        ]
    if kind == "single":
        return [resource_path(source["resource"], "textures", ".png")]
    return []


def build_lang(game: GameVersion) -> Pack:
    pack = Pack()
    pack.add(LANGUAGE_FILE, game.read(LANGUAGE_FILE))
    return pack


def build_legacy(game: GameVersion) -> Pack:
    pack = Pack()
    pack.add("minecraft/font/glyph_sizes.bin", game.read("minecraft/font/glyph_sizes.bin"))
    for name in game.jar.namelist():
        if name.startswith("assets/minecraft/textures/font/") and name.endswith(".png"):
            pack.add(name.removeprefix("assets/"), game.jar.read(name))
    return pack


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--version", help="modern game version (default: latest release)")
    args = parser.parse_args()

    modern = GameVersion(args.version)
    print(f"modern: {modern.id}")
    unifont = Pack()
    build_modern(modern, unifont).write(ASSETS_DIR / "modern.zip")
    unifont.write(ASSETS_DIR / "unifont.zip")
    build_sprites(modern).write(ASSETS_DIR / "sprites.zip")
    build_lang(modern).write(ASSETS_DIR / "lang.zip")

    legacy = GameVersion(LEGACY_VERSION)
    print(f"legacy: {legacy.id}")
    build_legacy(legacy).write(ASSETS_DIR / "legacy.zip")

    (ASSETS_DIR / "VERSIONS").write_text(f"modern {modern.id}\nlegacy {legacy.id}\n")


if __name__ == "__main__":
    main()
