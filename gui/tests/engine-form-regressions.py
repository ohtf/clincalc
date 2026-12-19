# SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Targeted synthetic cases for a local WASM playground build.

Run with Python Playwright and Chromium installed:
    python3 gui/tests/engine-form-regressions.py gui/dist-web
"""
import ast
from functools import partial
import json
import re
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import sys
import threading
from urllib.parse import parse_qs, unquote, urlsplit

from playwright.sync_api import expect, sync_playwright


class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, *_args):
        pass


def review_cases(page, base):
    report = page.get_by_role("link", name="Report a problem")
    request = page.get_by_label("Request JSON")
    status = page.locator("main [role=status]")
    requests = []
    page.on("request", lambda r: requests.append(r.url))

    def draft():
        url = urlsplit(report.get_attribute("href"))
        assert (url.scheme, url.netloc, url.path) == ("https", "github.com", "/ohtf/clincalc/issues/new")
        fields = parse_qs(url.query)
        assert set(fields) == {"title", "body"}
        assert "private-marker" not in str(fields)
        body = fields["body"][0]
        assert body.startswith("<!-- NEVER INCLUDE PATIENT INFORMATION -->\n\n")
        return body

    for fragment, result in [
        ("oxygenation_index?case=mmhg-1", "10 OI"),
        ("oxygenation_index?case=kpa-1", "9.999179"),
        ("mean_airway_pressure?case=square-1", "10 cmH2O"),
        ("daily_fluid_volume?case=daily-1", "102 mL/day"),
        ("glucose_infusion_rate?case=fractional-1", "5 mg/kg/min"),
        ("daily_electrolyte_amount?case=daily-1", "1.125 mmol/day"),
    ]:
        page.goto(f"{base}/?ignored=private-marker#{fragment}")
        expect(status).to_contain_text(f"Result: {result}")
        body = draft()
        assert f"https://ohtf.github.io/clincalc/try/#{fragment}\n" in body
        assert f"Result: {result}" in body and "expected answer and units" in body
        if fragment.endswith("mmhg-1"):
            assert json.loads(request.input_value()) == {
                "mean_airway_pressure_cm_h2o": 12, "fio2_fraction": 0.5,
                "pao2": {"value": 60, "unit": "mmhg"},
            }

    edited = json.loads(request.input_value())
    edited["weight_kg"] = 2.5
    request.fill(json.dumps(edited))
    expect(status).to_contain_text("Select Run")
    page.get_by_role("button", name="Run", exact=True).click()
    expect(status).to_contain_text("Result: 3.75 mmol/day")
    body = draft()
    assert "#daily_electrolyte_amount\n" in body
    assert all(text not in body for text in ["?case=", "3.75 mmol", "weight_kg", "Result:"])
    request.fill("private-marker")
    page.get_by_role("button", name="Run", exact=True).click()
    expect(status).to_contain_text("not valid JSON")
    assert draft() == body
    page.get_by_role("button", name="Restore the synthetic case").click()
    expect(status).to_contain_text("Result: 1.125 mmol/day")

    for fragment in ["oxygenation_index?case=unknown", "apgar?case=mmhg-1",
                     "oxygenation_index?case=mmhg-1&case=kpa-1", "%zz"]:
        page.goto(f"{base}/#{fragment}")
        expect(page.get_by_role("alert")).to_contain_text("Unknown test case")
        expect(request).to_have_count(0)
        expect(report).to_have_count(0)
    page.goto(f"{base}/#oxygenation_index")
    expect(request).to_have_value(re.compile(".*<number", re.S))
    assert "Result:" not in draft()
    page.get_by_role("link", name="Try synthetic case: mmhg-1").click()
    expect(status).to_contain_text("Result: 10 OI")
    assert not any("github.com/ohtf/clincalc/issues" in url or "case=" in url for url in requests)


def settings_links(page, base):
    form = page.locator(".calc-layout-form")
    request = page.get_by_label("Request JSON")
    report = page.get_by_role("link", name="Report a problem")
    copy = form.get_by_role("button", name="Copy settings link")
    add = form.get_by_role("button", name="Add settings to URL")
    reset = form.get_by_role("button", name="Reset the form")
    checked = form.locator("input[type=radio]:checked")
    result = form.locator("[data-result-state]")
    requests = []
    page.on("request", lambda r: requests.append(r.url))

    # Public bookmark examples, independent of the form declarations. Exercise
    # every supported key in a real control, including units containing / or %.
    for fragment in [
        "aa_gradient?pressure_unit=kPa",
        "ag_ratio?unit=g/dL",
        "bun_creatinine_ratio?urea_unit=mmol/L&creatinine_unit=mg/dL",
        "charlson?include_age_adjustment=no",
        "child_pugh?bilirubin_unit=umol/L&albumin_unit=g/dL",
        "cockcroft_gault?creatinine_unit=mg/dL",
        "corrected_calcium?calcium_unit=mmol/L&albumin_unit=g/L",
        "corrected_sodium?glucose_unit=mmol/L&method=hillier",
        "das28?marker=crp",
        "egfr?creatinine_unit=umol/L",
        "energy_requirement?equation=schofield",
        "fena?urine_creatinine_unit=mmol_l&plasma_creatinine_unit=umol_l",
        "feurea?urine_urea_unit=mmol_l&plasma_urea_unit=urea_mg_dl"
        "&urine_creatinine_unit=mg_dl&plasma_creatinine_unit=umol_l",
        "grace?creatinine_unit=mg/dL",
        "hba1c_eag?hba1c_unit=%25",
        "homa_ir?glucose_unit=mg/dL",
        "ldl_cholesterol?unit=mmol/L",
        "lights_criteria?protein_unit=g/dL",
        "meld?bilirubin_unit=mg/dL&creatinine_unit=umol/L",
        "meld_3?bilirubin_unit=umol/L&creatinine_unit=mg/dL&albumin_unit=g/L",
        "one_rep_max?formula=brzycki",
        "oxygenation_index?pao2_unit=mmHg",
        "sofa?bilirubin_unit=mg/dL&creatinine_unit=umol/L",
        "transferrin_saturation?unit=ug/dL",
        "uacr?acr_unit=mg/g",
        "ukeld?creatinine_unit=mg/dL&bilirubin_unit=mg/dL",
        "winters_formula?pressure_unit=kPa",
    ]:
        name, query = fragment.split("?")
        page.goto(f"{base}/#{fragment}")
        expect(copy).to_be_visible()
        expect(result).to_have_attribute("data-result-state", "incomplete")
        expected = [values[0] for values in parse_qs(query).values()]
        for value in set(expected):
            matches = form.locator(f'input[value="{value}"]:checked')
            expect(matches).to_have_count(expected.count(value))
            for match in matches.all():
                expect(match).to_be_visible()
        assert unquote(urlsplit(page.url).fragment) == unquote(fragment)
        reset.click()
        expect(page).to_have_url(f"{base}/#{name}")
        expect(copy).to_have_count(0)

    # A normal form stays private until the user asks for a settings link.
    page.goto(f"{base}/?ignored=private-marker#fena")
    for label, value in [("Urine sodium", "40"), ("Plasma sodium", "135"),
                         ("Urine creatinine", "5"), ("Plasma creatinine", "300")]:
        form.get_by_role("textbox", name=label, exact=True).fill(value)
    urine = form.get_by_role("radiogroup", name="Urine creatinine unit")
    plasma = form.get_by_role("radiogroup", name="Plasma creatinine unit")
    urine.get_by_text("mmol/L", exact=True).click()
    plasma.get_by_text("µmol/L", exact=True).click()
    expect(result.locator("h1")).to_have_text("1.78")
    link = f"{base}/#fena?urine_creatinine_unit=mmol_l&plasma_creatinine_unit=umol_l"
    page.context.grant_permissions(["clipboard-read", "clipboard-write"], origin=base)
    copy.click()
    expect(form.get_by_role("button", name="Link copied")).to_be_visible()
    assert page.evaluate("navigator.clipboard.readText()") == link
    assert urlsplit(page.url).fragment == "fena"
    length = page.evaluate("history.length")
    add.click()
    expect(page).to_have_url(link)
    expect(result.locator("h1")).to_have_text("1.78")
    body = parse_qs(urlsplit(report.get_attribute("href")).query)["body"][0]
    assert "#fena\n" in body
    assert all(item not in body for item in ["private-marker", "creatinine_unit", "1.78", "135"])
    urine.get_by_text("mg/dL", exact=True).click()
    expect(page).to_have_url(link.replace("mmol_l", "mg_dl"))
    assert page.evaluate("history.length") == length

    # Opening a link starts a new form even if the same bookmark was edited.
    page.goto(link)
    expect(urine.locator("input:checked")).to_have_value("mmol_l")
    expect(plasma.locator("input:checked")).to_have_value("umol_l")
    expect(result).to_have_attribute("data-result-state", "incomplete")
    expect(request).to_have_value(re.compile(".*<number", re.S))
    expect(form.get_by_role("textbox", name="Plasma sodium")).to_have_value("")
    page.locator("main").evaluate("m => m.scrollTop = m.scrollHeight")
    page.goto(f"{base}/#fena?plasma_creatinine_unit=mg_dl")
    expect(checked).to_have_count(1)
    expect(plasma.locator("input:checked")).to_have_value("mg_dl")
    expect(form.get_by_role("status")).to_be_in_viewport()
    page.go_back()
    expect(checked).to_have_count(2)
    page.go_forward()
    expect(checked).to_have_count(1)

    page.goto(f"{base}/#uacr?acr_unit=mg/g")
    form.get_by_text("Urine albumin and creatinine", exact=True).click()
    expect(page).to_have_url(f"{base}/#uacr")
    expect(copy).to_have_count(0)

    page.goto(f"{base}/#oxygenation_index?pao2_unit=kPa")
    for label, value in [("Mean airway pressure", "12"), ("FiO₂ fraction", "0.5"), ("Arterial PaO₂", "8")]:
        form.get_by_role("textbox", name=label, exact=True).fill(value)
    expect(result.locator("h1")).to_have_text(re.compile("^9.999179"))
    assert json.loads(request.input_value())["pao2"] == {"value": 8, "unit": "kpa"}
    form.get_by_role("radio", name="mmHg").check()
    expect(form.get_by_role("textbox", name="Arterial PaO₂")).to_have_value("")
    expect(request).to_have_value(re.compile(".*<number", re.S))
    form.get_by_role("textbox", name="Arterial PaO₂").fill("60")
    expect(result.locator("h1")).to_have_text("10")
    reset.click()
    expect(request).to_have_value(re.compile(".*<number", re.S))
    expect(checked).to_have_count(0)
    expect(page).to_have_url(f"{base}/#oxygenation_index")

    for fragment in [
        "bmi?weight_kg=60", "egfr?age=70&creatinine_unit=mg/dL", "egfr?sex=male",
        "fena?urine_creatinine_unit=mg_dl&urine_creatinine_unit=mmol_l",
        "egfr?creatinine_unit=bad", "egfr?__proto__=x", "egfr??creatinine_unit=mg/dL",
        "hba1c_eag?hba1c_unit=%", "corrected_sodium?method=katz&",
        "oxygenation_index?case=mmhg-1&pao2_unit=kPa", "mean_airway_pressure?square_wave=true",
    ]:
        page.goto(f"{base}/#{fragment}")
        expect(page.get_by_role("alert")).to_contain_text("invalid settings")
        expect(form).to_have_count(0)
        expect(report).to_have_count(0)
    assert not any("creatinine_unit" in url or "pao2_unit" in url for url in requests)


def python_example(page, form_input):
    page.get_by_role("tab", name="Python").click()
    panel = page.get_by_role("tabpanel", name="Python")
    request = page.get_by_label("Request JSON")

    def check(expected):
        code = panel.locator("pre").text_content()
        assert code.startswith("import clincalc\n\ninputs = {\n")
        assert 'result = clincalc.calculate("fena", inputs)' in code
        assert code.endswith('print(result["result"])')
        # Check Python syntax and the data without executing editor contents.
        assignment = ast.parse(code).body[1]
        assert isinstance(assignment.value, ast.Dict)
        assert ast.literal_eval(assignment.value) == expected

    check(form_input)
    # Exercise the renderer independently of the FENa input schema.
    edited = {
        "true": [True, False, None, 0.5, {}, []],
        "nested": {"quoted\"key": 'true false null "µmol/L"\nC:\\example'},
    }
    request.fill(json.dumps(edited))
    check(edited)
    for invalid in ['{"unfinished":', "[]", "null", '{"overflow":1e999}']:
        request.fill(invalid)
        expect(panel).to_contain_text("Enter a valid JSON object")
        expect(panel.locator("pre")).to_have_count(0)
    request.fill(json.dumps(form_input))
    check(form_input)


def run(page, base):
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    form = page.locator(".calc-layout-form")
    state = form.locator("[data-result-state]")
    request = page.get_by_label("Request JSON")

    def goto(name):
        page.goto(f"{base}/#{name}")
        form.wait_for()

    def fill(values):
        for label, value in values.items():
            form.get_by_role("textbox", name=label, exact=True).fill(value)

    def choose(group, label):
        form.get_by_role("radiogroup", name=group, exact=True).get_by_text(label, exact=True).click()

    goto("fena")
    fill({"Urine sodium": "40", "Plasma sodium": "135", "Urine creatinine": "5", "Plasma creatinine": "300"})
    choose("Urine creatinine unit", "mmol/L")
    expect(state).to_have_attribute("data-result-state", "incomplete")
    choose("Plasma creatinine unit", "µmol/L")
    expect(state).to_have_attribute("data-result-state", "ready")
    expect(state.locator("h1")).to_have_text("1.78")
    data = json.loads(request.input_value())
    assert data["urine_creatinine_unit"] == "mmol_l"
    assert data["plasma_creatinine_unit"] == "umol_l"
    python_example(page, data)

    goto("feurea")
    fill({"Urine urea": "100", "Plasma urea": "28", "Urine creatinine": "10", "Plasma creatinine": "250"})
    choose("Urine urea unit", "Urea mmol/L")
    choose("Plasma urea unit", "Urea nitrogen mg/dL")
    choose("Urine creatinine unit", "mmol/L")
    choose("Plasma creatinine unit", "µmol/L")
    expect(state.locator("h1")).to_have_text("25.0")

    goto("map")
    fill({"Systolic BP": "90", "Diastolic BP": "52.485"})
    expect(state.locator("h1")).to_have_text("64.99")
    expect(state.get_by_text("Below 65 mmHg", exact=True)).to_be_visible()
    fill({"Diastolic BP": "52.5"})
    expect(state.locator("h1")).to_have_text("65.0")

    goto("winters_formula")
    fill({"Bicarbonate": "20", "Measured PaCO2": "5.1"})
    expect(state).to_have_attribute("data-result-state", "incomplete")
    choose("PaCO2 unit", "kPa")
    expect(state).to_have_attribute("data-result-state", "ready")
    expect(state.get_by_text("Appropriate compensation", exact=True)).to_be_visible()
    assert json.loads(request.input_value())["measured_paco2_kpa"] == 5.1
    choose("PaCO2 unit", "mmHg")
    expect(state).to_have_attribute("data-result-state", "incomplete")

    goto("gestational_age")
    months = form.get_by_role("radiogroup", name="Month", exact=True)
    months.nth(0).get_by_text("Jan", exact=True).click()
    months.nth(1).get_by_text("Jan", exact=True).click()
    for year in form.get_by_role("textbox", name="Year", exact=True).all():
        year.fill("2026")
    days = form.get_by_role("textbox", name="Day", exact=True)
    days.nth(0).fill("1")
    days.nth(1).fill("5")
    fill({"Usual cycle length": "35"})
    expect(state).to_have_attribute("data-result-state", "incomplete")
    expect(state.get_by_text("precedes the cycle-adjusted start", exact=False)).to_be_visible()
    months.nth(1).get_by_text("Oct", exact=True).click()
    days.nth(1).fill("15")
    expect(state).to_have_attribute("data-result-state", "ready")
    expect(state.get_by_text("Gestational age 40 weeks 0 days", exact=False)).to_be_visible()

    goto("epds")
    expect(form.get_by_text("Use an authorised copy", exact=False)).to_be_visible()
    for i in range(1, 11):
        group = f"Item {i}" if i < 10 else "Item 10 (self-harm)"
        if i == 10:
            answer = "1st answer (scores 3)"
        elif i in (1, 2, 4):
            answer = "1st answer (scores 0)"
        else:
            answer = "4th answer (scores 0)"
        choose(group, answer)
    expect(state.locator("h1")).to_have_text("3")
    assert json.loads(request.input_value())["responses"] == [0] * 9 + [3]
    expect(state.get_by_text("Item 10", exact=False).first).to_be_visible()
    settings_links(page, base)
    review_cases(page, base)
    assert not errors, errors


with ThreadingHTTPServer(("127.0.0.1", 0), partial(QuietHandler, directory=sys.argv[1])) as server:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path="/usr/bin/chromium")
        run(browser.new_page(viewport={"width": 1600, "height": 1000}), f"http://127.0.0.1:{server.server_port}")
        print("PASS: Python examples, mixed units, MAP threshold, gestational dating, EPDS, settings links, synthetic cases and issue drafts")
    server.shutdown()
