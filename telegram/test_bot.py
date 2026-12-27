#!/usr/bin/env python3
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(__file__)))
import bot
assert "cannot_judge" in bot.format_sources({"sources":[
    {"name_zh":"放流水","name_en":"Effluent","status":"cannot_judge","count":0,
     "official_url":"https://data.moenv.gov.tw/"}]})
assert "無法判讀" in bot.format_points({"points":[
    {"name":"x","county":"臺北市","district":"","value":None,"unit":""}]})
assert "cannot judge" in bot.format_points({"points":[]})
print("telegram tests ok")
