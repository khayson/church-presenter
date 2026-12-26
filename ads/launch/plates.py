"""Makes the film's pictures from the CC0 photos that come with Celer: black and white, with the microphone and the people cut out."""
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
P = '../../ui/public/photos/'
rng = np.random.default_rng(7)

# The microphone, moved to the right; the plain background is mirrored to fill the left.
im = Image.open(P + 'microphone.jpg').convert('L').crop((0, 20, 1920, 1258)); X = 640
plate = Image.new('L', (2200, 1238)); plate.paste(im.transpose(Image.FLIP_LEFT_RIGHT).crop((1920 - X, 0, 1920, 1238)), (0, 0)); plate.paste(im, (X, 0))
a = np.asarray(plate, float) / 255
plate = Image.fromarray((np.clip((a - .06) * 1.25, 0, 1) ** 1.05 * 255).astype('uint8'))
plate.save('assets/mic.jpg', quality=90)
shape = [(722,505),(730,400),(748,290),(765,235),(800,198),(860,183),(960,176),(1060,186),(1125,207),(1165,245),(1178,300),(1188,400),(1194,505),(1209,517),(1211,710),(1200,722),(1192,800),(1165,900),(1135,975),(1122,1040),(1117,1110),(1115,1275),(798,1275),(794,1110),(788,1040),(775,975),(745,900),(718,800),(711,722),(702,710),(702,517)]
m = Image.new('L', (2200, 1238)); ImageDraw.Draw(m).polygon([(x + X, y - 20) for x, y in shape], fill=255); m = m.filter(ImageFilter.GaussianBlur(1.6))
Image.merge('LA', (plate, m)).save('assets/mic-cut.png')

# The people: on the right they stand dark against bright haze; on the left they are drawn round by hand.
g = Image.open(P + 'raised-hand.jpg').convert('L'); s = np.asarray(g.filter(ImageFilter.GaussianBlur(2.2)), float)
bright = Image.fromarray(np.where(s > 74, 255, 0).astype('uint8'))
ImageDraw.Draw(bright).rectangle((0, 0, 1919, 180), fill=255)       # above every head
ImageDraw.Draw(bright).rectangle((0, 0, 950, 1279), fill=0)
ImageDraw.floodfill(bright, (1500, 60), 128)
back = np.asarray(bright) == 128
back[:, :950] = False
left = Image.new('L', g.size); ImageDraw.Draw(left).polygon([(0,215),(120,190),(240,205),(320,265),(375,340),(400,425),(490,412),(525,430),(540,470),(548,505),(562,525),(571,570),(568,610),(622,610),(638,560),(650,490),(682,440),(730,408),(800,395),(860,404),(912,432),(940,480),(951,540),(951,1280),(0,1280)], fill=255)
fg = np.where(back, 0, 255).astype('uint8'); fg[:, :951] = np.asarray(left)[:, :951]
right = Image.new('L', g.size); d = ImageDraw.Draw(right)   # two heads the haze has eaten into
d.polygon([(1560,700),(1560,650),(1540,610),(1515,560),(1510,490),(1525,440),(1560,402),(1600,381),(1640,374),(1690,384),(1725,405),(1742,440),(1746,490),(1757,560),(1750,620),(1722,660),(1716,705)], fill=255)
d.polygon([(1920,392),(1880,415),(1850,450),(1842,490),(1845,550),(1862,600),(1882,640),(1882,660),(1920,690)], fill=255)
d.polygon([(1716,650),(1756,606),(1815,632),(1870,655),(1900,650),(1900,760),(1716,760)], fill=255)
fg = np.maximum(fg, np.asarray(right)); fg[:430, 1440:1505] = 0; fg[:372, 1440:] = 0; fg[430:600, 1752:1838] = 0
fg = Image.fromarray(fg).filter(ImageFilter.MedianFilter(5)).filter(ImageFilter.GaussianBlur(1.5))
b = np.asarray(g, float) / 255
X, Y = np.meshgrid(np.arange(1920), np.arange(1280))
fog = .135 + .3 * np.clip((X - 1100) / 350, 0, 1) * np.clip((900 - Y) / 450, 0, 1)   # the haze lies over the people on the right
crowd = Image.fromarray((np.clip((b - fog) * 1.5, 0, 1) ** .9 * 255).astype('uint8'))
Image.merge('LA', (crowd, fg)).crop((430, 0, 1920, 1280)).save('assets/crowd.png')
Image.merge('LA', (crowd, fg)).save('assets/crowd-wide.png')

# The lit haze without the people, and a plaster wall for the screen to light.
h = np.asarray(g.filter(ImageFilter.GaussianBlur(60)), float); x = np.linspace(0, 1, 1920)[None]; y = np.linspace(0, 1, 1080)[:, None]
n = sum(np.asarray(Image.fromarray(rng.random((1080 // k + 2, 1920 // k + 2)).astype('float32')).resize((1920, 1080), Image.BICUBIC)) * w for k, w in ((2, .1), (6, .12), (40, .3), (160, .48)))
haze = np.exp(-(((x - .62) / .5) ** 2 + ((y - .18) / .75) ** 2)) * (.62 + .5 * n)
Image.fromarray((np.clip(haze, 0, 1) * 235).astype('uint8')).save('assets/haze.jpg', quality=90)
Image.fromarray((np.clip(.4 + .2 * (n - .5) + .05 * rng.standard_normal(n.shape), 0, 1) * 255).astype('uint8')).save('assets/wall.jpg', quality=88)
