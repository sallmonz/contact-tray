# Generates the original placeholder app icon (rounded square + letter C); needs Pillow.
from PIL import Image, ImageDraw
import sys
S = 1024
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)
d.rounded_rectangle((64, 64, S - 64, S - 64), radius=200, fill=(37, 99, 235, 255))
d.ellipse((272, 272, 752, 752), outline=(255, 255, 255, 255), width=96)
d.rectangle((560, 400, 800, 624), fill=(37, 99, 235, 255))
img.save(sys.argv[1] if len(sys.argv) > 1 else "icon.png")
