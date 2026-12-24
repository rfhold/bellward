"""stack.py OUT WIDTH IMG...: pictures one above the other"""
import sys; from PIL import Image
o, w, *f = sys.argv[1:]; a = [Image.open(x) for x in f]; a = [x.resize((int(w), int(x.height * int(w) / x.width)), Image.LANCZOS) for x in a]; c = Image.new('RGB', (int(w), sum(x.height for x in a))); y = 0
for x in a: c.paste(x, (0, y)); y += x.height
c.save(o, quality=90)
