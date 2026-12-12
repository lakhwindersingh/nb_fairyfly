#!/usr/bin/env python3
"""
Percipience IntelliJ IDEA & PyCharm Plugin Packager
Bundles Kotlin/Java classes, resources, plugin.xml, percipience runtime assets,
and generates both standard JetBrains Plugin distribution JAR & ZIP archives
as well as the encrypted domain .nbpack envelope across Free, Team, Business,
and Enterprise tiers for permission-aware testing.
"""

import io
import os
import sys
import zipfile
import shutil
import hashlib
import argparse
import subprocess
from pathlib import Path

PLUGIN_ROOT = Path(__file__).resolve().parent
REPO_ROOT = PLUGIN_ROOT.parents[2]
DIST_DIR = PLUGIN_ROOT / "build" / "distributions"
OUT_BUNDLE = REPO_ROOT / ".nb" / "bundles"
PLANS_DIR = REPO_ROOT / ".nb" / "plan"

sys.path.insert(0, str(REPO_ROOT / ".nb" / "core_legacy"))
sys.path.insert(0, str(REPO_ROOT / ".nb" / "core"))
sys.path.insert(0, str(REPO_ROOT / "workplace" / "core"))


def compile_kotlin_sources():
    """Compiles all Kotlin source files into build/classes/kotlin/main using the local IDE kotlinc compiler."""
    classes_dir = PLUGIN_ROOT / "build" / "classes" / "kotlin" / "main"
    src_kotlin = PLUGIN_ROOT / "src" / "main" / "kotlin"
    kt_files = [str(p) for p in src_kotlin.rglob("*.kt")]
    if not kt_files:
        return

    kotlinc_candidates = [
        Path(os.environ.get("KOTLINC_PATH", "")) if os.environ.get("KOTLINC_PATH") else None,
        Path.home() / "Applications/IntelliJ IDEA.app/Contents/plugins/Kotlin/kotlinc/bin/kotlinc",
        Path("/Applications/IntelliJ IDEA.app/Contents/plugins/Kotlin/kotlinc/bin/kotlinc"),
        Path.home() / "Applications/PyCharm.app/Contents/plugins/Kotlin/kotlinc/bin/kotlinc",
        Path("/Applications/PyCharm.app/Contents/plugins/Kotlin/kotlinc/bin/kotlinc"),
    ]
    which_kotlinc = shutil.which("kotlinc")
    if which_kotlinc:
        kotlinc_candidates.append(Path(which_kotlinc))

    kotlinc_bin = None
    for cand in kotlinc_candidates:
        if cand and cand.is_file() and os.access(str(cand), os.X_OK):
            kotlinc_bin = str(cand)
            break

    if not kotlinc_bin:
        print("⚠️ kotlinc not found; proceeding with existing compiled classes.")
        return

    idea_root = None
    for cand_root in [
        Path(os.environ.get("IDEA_HOME", "")) if os.environ.get("IDEA_HOME") else None,
        Path.home() / "Applications/IntelliJ IDEA.app/Contents",
        Path("/Applications/IntelliJ IDEA.app/Contents"),
        Path.home() / "Applications/PyCharm.app/Contents",
        Path("/Applications/PyCharm.app/Contents"),
    ]:
        if cand_root and cand_root.is_dir():
            idea_root = cand_root
            break

    if not idea_root:
        print("⚠️ IDE installation root not found for classpath; proceeding with existing compiled classes.")
        return

    jars = [str(p) for p in (idea_root / "lib").glob("*.jar")]
    jars += [str(p) for p in idea_root.glob("plugins/Kotlin/kotlinc/lib/*.jar")]
    jars += [str(p) for p in idea_root.glob("plugins/Kotlin/lib/*.jar")]
    jars += [str(p) for p in idea_root.glob("plugins/terminal/lib/*.jar")]
    cp = ":".join(jars)

    classes_dir.mkdir(parents=True, exist_ok=True)
    cmd = [kotlinc_bin, "-cp", cp] + kt_files + ["-d", str(classes_dir)]
    print(f"🔨 Compiling {len(kt_files)} Kotlin source files with kotlinc...")
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        print(f"❌ kotlinc compilation failed:\n{res.stderr}")
        raise RuntimeError(f"Kotlin compilation failed: {res.stderr}")
    print(f"✅ Successfully compiled Kotlin classes to {classes_dir}")


def build_intellij_plugin_jar(jar_path: Path):
    """Builds the plugin JAR containing classes, META-INF, and embedded runtime."""
    classes_dir = PLUGIN_ROOT / "build" / "classes" / "kotlin" / "main"
    src_kotlin = PLUGIN_ROOT / "src" / "main" / "kotlin"
    resources_dir = PLUGIN_ROOT / "src" / "main" / "resources"

    jar_path.parent.mkdir(parents=True, exist_ok=True)

    with zipfile.ZipFile(jar_path, "w", zipfile.ZIP_DEFLATED) as z:
        # 1. Add compiled classes if present
        if classes_dir.exists():
            for f in classes_dir.rglob("*"):
                if f.is_file():
                    arcname = str(f.relative_to(classes_dir))
                    z.write(f, arcname)

        # 2. Add Kotlin source files (for source JAR & SDK inspection)
        if src_kotlin.exists():
            for f in src_kotlin.rglob("*.kt"):
                if f.is_file():
                    arcname = "src/" + str(f.relative_to(src_kotlin))
                    z.write(f, arcname)

        # 3. Add resources (META-INF, percipience runtime)
        if resources_dir.exists():
            for f in resources_dir.rglob("*"):
                if f.is_file():
                    arcname = str(f.relative_to(resources_dir))
                    z.write(f, arcname)

    print(f"📦 Built Plugin JAR: {jar_path} ({jar_path.stat().st_size:,} bytes)")


def build_intellij_plugin_zip(jar_path: Path, zip_path: Path, tier_label: str = "Community"):
    """Builds the standard JetBrains plugin distribution ZIP (lib/plugin.jar structure)."""
    zip_path.parent.mkdir(parents=True, exist_ok=True)
    plugin_folder_name = "percipience-intellij-plugin"

    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as z:
        # Put jar under <plugin-name>/lib/<plugin-name>.jar
        arcname = f"{plugin_folder_name}/lib/{jar_path.name}"
        z.write(jar_path, arcname)

        # Add README & user guide inside zip root
        guide = PLUGIN_ROOT / "PLUGIN_USER_GUIDE.md"
        if guide.exists():
            z.write(guide, f"{plugin_folder_name}/PLUGIN_USER_GUIDE.md")

        # Add plugin manifest copy
        plugin_xml = PLUGIN_ROOT / "src" / "main" / "resources" / "META-INF" / "plugin.xml"
        if plugin_xml.exists():
            z.write(plugin_xml, f"{plugin_folder_name}/META-INF/plugin.xml")

    print(f"📦 Built Plugin ZIP Distribution: {zip_path} ({zip_path.stat().st_size:,} bytes)")


def provision_runtime_bundle(tier: str, tenant_id: str, target: str = "intellij"):
    # Try the workspace-root binary first (canonical path after §5.1 migration)
    for rust_bin_candidate in [
        REPO_ROOT / "percipience",
        REPO_ROOT / ".nb" / "bin" / "percipience",
        REPO_ROOT / "target" / "release" / "percipience",
    ]:
        if rust_bin_candidate.exists() and os.access(str(rust_bin_candidate), os.X_OK):
            print(f"🦀 Running native Rust packager: {rust_bin_candidate.name} commercial provision --target {target} --tier {tier} --tenant {tenant_id}")
            res = subprocess.run(
                [str(rust_bin_candidate), "commercial", "provision",
                 "--target", target, "--tier", tier, "--tenant", tenant_id],
                capture_output=True, text=True
            )
            if res.returncode == 0:
                print(res.stdout.strip())
                return
            else:
                print(f"⚠️  Rust packager error: {res.stderr.strip()}")
                break
    # Fallback: attempt Python core import (may not be available after migration)
    try:
        sys.path.insert(0, str(REPO_ROOT / ".nb" / "core_legacy"))
        sys.path.insert(0, str(REPO_ROOT / "workplace" / "core"))
        from commercial_packager_provisioner import CommercialPackagerProvisioner
        CommercialPackagerProvisioner.provision_target(
            workspace_root=REPO_ROOT,
            tenant_id=tenant_id,
            tier=tier if tier.startswith("plan_") else f"plan_{tier}",
            target=target
        )
    except ImportError:
        raise RuntimeError(
            "Cannot provision: Rust binary not found and Python core not available. "
            "Ensure ./percipience binary exists in workspace root."
        )


def package_intellij_bundle(target_tier: str = "all"):
    """Generates JAR, ZIP, tier-specific bundles, and .nbpack layer package for IntelliJ / PyCharm."""
    DIST_DIR.mkdir(parents=True, exist_ok=True)
    OUT_BUNDLE.mkdir(parents=True, exist_ok=True)

    # Compile fresh classes first
    compile_kotlin_sources()

    tiers = ["free", "team", "business", "enterprise"] if target_tier == "all" else [target_tier.replace("plan_", "")]

    # 1. Build tier-specific bundles
    for t in tiers:
        tier_plan_id = f"plan_{t}"
        print(f"\n🚀 Provisioning runtime bundle for tier: {tier_plan_id}...")
        provision_runtime_bundle(tier=t, tenant_id=f"tenant_{t}_test", target="intellij")

        tier_jar = DIST_DIR / f"percipience-intellij-plugin-{t}-1.0.0.jar"
        tier_zip = DIST_DIR / f"percipience-intellij-plugin-{t}-1.0.0.zip"
        build_intellij_plugin_jar(tier_jar)
        build_intellij_plugin_zip(tier_jar, tier_zip, tier_label=t.capitalize())

        shutil.copy2(tier_jar, OUT_BUNDLE / tier_jar.name)
        shutil.copy2(tier_zip, OUT_BUNDLE / tier_zip.name)

    # 2. Build default universal bundle (provisioned with plan_free as canonical base)
    provision_runtime_bundle(tier="free", tenant_id="tenant_community_default", target="intellij")
    default_jar = DIST_DIR / "percipience-intellij-plugin-1.0.0.jar"
    default_zip = DIST_DIR / "percipience-intellij-plugin-1.0.0.zip"
    build_intellij_plugin_jar(default_jar)
    build_intellij_plugin_zip(default_jar, default_zip, tier_label="Universal")
    shutil.copy2(default_jar, OUT_BUNDLE / default_jar.name)
    shutil.copy2(default_zip, OUT_BUNDLE / default_zip.name)

    # 3. Compile .nbpack layer via Rust CLI
    plan_file = PLANS_DIR / "l1" / "intellij-pycharm-plugin" / "detailed.md"
    nbpack_path = OUT_BUNDLE / "intellij_pycharm_plugin_domain.nbpack"
    if plan_file.exists():
        print(f"🔒 Compiling .nbpack layer from {plan_file}...")
        rust_bin = None
        for cand in [REPO_ROOT / "percipience", REPO_ROOT / ".nb" / "bin" / "percipience", REPO_ROOT / "target" / "release" / "percipience"]:
            if cand.exists() and os.access(str(cand), os.X_OK):
                rust_bin = str(cand)
                break
        if rust_bin:
            res = subprocess.run(
                [rust_bin, "layer", "pack", "--plan", str(plan_file), "--output", str(nbpack_path)],
                capture_output=True, text=True
            )
            if res.returncode == 0:
                print(f"✅ Generated .nbpack domain layer: {nbpack_path} ({nbpack_path.stat().st_size:,} bytes)")
            else:
                print(f"⚠️  .nbpack compilation skipped: {res.stderr.strip()}")
        else:
            print("⚠️  Skipping .nbpack compilation: Rust binary not found")

    print(f"\n✨ All IntelliJ Plugin bundles successfully created in {OUT_BUNDLE}:")
    for f in OUT_BUNDLE.glob("percipience-intellij-plugin*"):
        print(f"   • {f.name} ({f.stat().st_size:,} bytes)")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Package Percipience IntelliJ Plugin")
    parser.add_argument("--tier", choices=["all", "free", "team", "business", "enterprise"], default="all", help="Tier to package")
    args = parser.parse_args()
    package_intellij_bundle(target_tier=args.tier)
