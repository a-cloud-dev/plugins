import sys
from pptx import Presentation
from pptx.util import Inches, Pt
from pptx.chart.data import CategoryChartData
from pptx.enum.chart import XL_CHART_TYPE

prs = Presentation()
prs.slide_width = Inches(13.333)
prs.slide_height = Inches(7.5)
title_slide, content, two = prs.slide_layouts[0], prs.slide_layouts[1], prs.slide_layouts[3]

s = prs.slides.add_slide(title_slide)
s.shapes.title.text = "Quartalsbericht Q3"
s.placeholders[1].text = "Vertrieb und Betrieb, Nordregion"
s.notes_slide.notes_text_frame.text = "Begrüßung, Agenda in drei Punkten."

s = prs.slides.add_slide(content)
s.shapes.title.text = "Kennzahlen im Überblick"
body = s.placeholders[1].text_frame
body.text = "Umsatz 4,2 Mio. EUR, plus 12 Prozent"
for line in ("Neukunden 87, davon 31 im Mittelstand", "Verfügbarkeit 99,95 Prozent", "Supportzeit im Median 2,4 Stunden"):
    body.add_paragraph().text = line
s.notes_slide.notes_text_frame.text = "Zahlen aus dem Controlling, Stand Monatsende."

s = prs.slides.add_slide(two)
s.shapes.title.text = "Risiken und Maßnahmen"
left, right = s.placeholders[1].text_frame, s.placeholders[2].text_frame
left.text = "Risiken"
for line in ("Lieferengpass bei Servern", "Fachkräftemangel im Betrieb"):
    left.add_paragraph().text = line
right.text = "Maßnahmen"
for line in ("Zweiter Lieferant bis Q4", "Ausbildungsprogramm mit 6 Plätzen"):
    right.add_paragraph().text = line

s = prs.slides.add_slide(prs.slide_layouts[5])
s.shapes.title.text = "Umsatz nach Quartal"
data = CategoryChartData()
data.categories = ["Q1", "Q2", "Q3", "Q4 Plan"]
data.add_series("Umsatz in Mio. EUR", (3.4, 3.8, 4.2, 4.6))
s.shapes.add_chart(XL_CHART_TYPE.COLUMN_CLUSTERED, Inches(1), Inches(1.8), Inches(11), Inches(5), data)

prs.save(sys.argv[1])
