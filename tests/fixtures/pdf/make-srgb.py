"""Writes srgb.icc: littleCMS's built-in sRGB profile."""

from pathlib import Path

from PIL import ImageCms

profile = ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB"))
(Path(__file__).parent / "srgb.icc").write_bytes(profile.tobytes())
