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
    expect(result.locator(".score-value")).to_have_text("1.78")
    link = f"{base}/#fena?urine_creatinine_unit=mmol_l&plasma_creatinine_unit=umol_l"
    page.context.grant_permissions(["clipboard-read", "clipboard-write"], origin=base)
    copy.click()
    expect(form.get_by_role("button", name="Link copied")).to_be_visible()
    assert page.evaluate("navigator.clipboard.readText()") == link
    assert urlsplit(page.url).fragment == "fena"
    length = page.evaluate("history.length")
    add.click()
    expect(page).to_have_url(link)
    expect(result.locator(".score-value")).to_have_text("1.78")
    body = parse_qs(urlsplit(report.get_attribute("href")).query)["body"][0]
    assert "#fena\n" in body
    assert all(item not in body for item in ["private-marker", "creatinine_unit", "1.78", "135"])
    urine.get_by_text("mg/dL", exact=True).click()
    expect(form.get_by_role("textbox", name="Urine creatinine")).to_have_value("")
    expect(form.get_by_role("textbox", name="Plasma creatinine")).to_have_value("300")
    expect(result).to_have_attribute("data-result-state", "incomplete")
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
    expect(result.locator(".score-value")).to_have_text(re.compile("^9.999179"))
    assert json.loads(request.input_value())["pao2"] == {"value": 8, "unit": "kpa"}
    form.get_by_role("radio", name="mmHg").check()
    expect(form.get_by_role("textbox", name="Arterial PaO₂")).to_have_value("")
    expect(request).to_have_value(re.compile(".*<number", re.S))
    form.get_by_role("textbox", name="Arterial PaO₂").fill("60")
    expect(result.locator(".score-value")).to_have_text("10")
    reset.click()
    expect(page.get_by_role("dialog")).to_contain_text("removes settings from the URL")
    page.get_by_role("button", name="Reset and discard edits").click()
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


def feverpain_review(page, base):
    page.goto(f"{base}/#feverpain")
    form = page.locator(".calc-layout-form")
    score = form.locator(".score-value")
    none = form.get_by_role("checkbox", name="None apply")
    fever = form.get_by_role("checkbox", name="Fever in the last 24 hours")
    reset = form.get_by_role("button", name="Reset the form")
    dialog = page.get_by_role("dialog")

    def unreviewed():
        expect(form.locator("[data-result-state]")).to_have_attribute("data-result-state", "incomplete")
        expect(score).to_have_count(0)
        expect(form.locator(".clipboard-preview")).to_have_count(0)
        expect(form.get_by_text("Usually no antibiotic", exact=False)).to_have_count(0)
        expect(page.get_by_text("Template", exact=True)).to_be_visible()
        expect(none).not_to_be_checked()

    unreviewed()
    reset.click()
    expect(dialog).to_have_count(0)
    none.press("Space")
    expect(score).to_have_text("0")
    expect(form.get_by_role("button", name="Copy form summary")).to_be_enabled()
    expect(form.get_by_label("Paste-ready summary")).to_have_value(re.compile("No criteria met"))
    assert list(json.loads(page.get_by_label("Request JSON").input_value()).values()) == [False] * 5
    fever.check()
    expect(none).not_to_be_checked()
    expect(none).to_be_disabled()
    expect(score).to_have_text("1")
    expect(form.get_by_label("Paste-ready summary")).to_have_value(re.compile("under 5, see NICE NG143"))
    reset.click()
    expect(dialog.get_by_role("button", name="Cancel")).to_be_focused()
    page.keyboard.press("Escape")
    expect(dialog).to_have_count(0)
    expect(score).to_have_text("1")
    fever.uncheck()
    unreviewed()
    none.check()
    reset.click()
    dialog.get_by_role("button", name="Reset and discard edits").click()
    unreviewed()


def navigation(page, base):
    page.goto(f"{base}/")
    search = page.get_by_role("textbox", name="Filter calculators")
    catalogue = page.get_by_role("navigation")
    links = catalogue.get_by_role("link")
    expect(page.locator("main input[type=checkbox]")).to_have_count(6)
    for criterion in page.locator("main input[type=checkbox]").all()[:4]:
        criterion.check()
    expect(page.locator(".score-value")).to_have_text("4")
    search.press("Enter")
    search.fill("sore throat")
    expect(links.first).to_have_attribute("href", "#feverpain")
    search.press("Enter")
    expect(page.locator("main")).to_be_focused()
    expect(page.locator(".score-value")).to_have_text("4")
    expect(page).to_have_url(f"{base}/")
    for term in ("renal", "creatinine", "acute kidney injury"):
        search.fill(term)
        expect(catalogue.locator('a[href="#fena"]')).to_be_visible()
        expect(catalogue.locator('a[href="#feurea"]')).to_be_visible()
    page.goto(f"{base}/#fenna")
    expect(page.get_by_role("alert")).to_contain_text("Unknown calculator")
    expect(page.locator("[data-result-state], .clipboard-preview")).to_have_count(0)
    page.get_by_role("button", name="Search calculators").click()
    expect(search).to_be_focused()
    page.goto(f"{base}/#feverpain")
    locale = page.get_by_role("combobox", name="Locale")
    locale.click()
    page.get_by_role("option", name="Español").click()
    expect(page.get_by_text("This calculator is available in English.", exact=False)).to_be_visible()
    expect(page.locator("html")).to_have_attribute("lang", "en")
    locale.click()
    page.get_by_role("option", name="English").click()
    expect(links.first).to_be_visible()
    assert all(href.startswith("#") for href in links.evaluate_all("els => els.map(e => e.getAttribute('href'))"))
    search.fill(" no-matching-calculator ")
    expect(catalogue.get_by_role("status")).to_contain_text("0 of")
    catalogue.get_by_text("Clear search").click()
    expect(search).to_be_focused()
    search.fill(" FeNa ")
    expect(links).to_have_count(1)
    search.press("Tab")
    expect(links).to_be_focused()
    links.press("Enter")
    expect(page.locator("main")).to_be_focused()
    expect(links).to_have_attribute("aria-current", "page")
    expect(page.locator("main h1")).to_have_text("FENa")
    search.fill("feverpain")
    search.press("Enter")
    expect(page.locator("main h1")).to_have_text("FeverPAIN")
    page.set_viewport_size({"width": 390, "height": 844})
    burger = page.get_by_label("Toggle calculator navigation")
    burger.click()
    expect(search).to_be_focused()
    search.press("Escape")
    expect(burger).to_be_focused()
    expect(page.locator("nav")).to_have_js_property("inert", True)
    page.locator("nav input").focus()
    expect(burger).to_be_focused()
    burger.click()
    expect(search).to_be_focused()
    search.fill("fena")
    search.press("ArrowDown")
    expect(links).to_be_focused()
    links.press("Tab")
    expect(catalogue.get_by_role("button", name="Close catalogue")).to_be_focused()
    search.press("Enter")
    expect(page.locator("main h1")).to_have_text("FENa")
    expect(page.locator("main")).to_be_focused()
    page.get_by_role("button", name="Jump to result").click()
    expect(page.get_by_role("region", name="Form result")).to_be_in_viewport()
    page.set_viewport_size({"width": 1600, "height": 1000})
    search.fill("")


def independent_json_and_summary(page, base):
    page.goto(f"{base}/#fena?urine_creatinine_unit=umol_l&plasma_creatinine_unit=umol_l")
    form = page.locator(".calc-layout-form")
    request = page.get_by_label("Request JSON")
    run = page.get_by_role("button", name="Run", exact=True)
    summary = page.get_by_label("Paste-ready summary")
    copy = form.get_by_role("button", name="Copy form summary")
    expect(page.get_by_text("Template", exact=True)).to_be_visible()
    expect(run).to_be_disabled()
    request.press("Control+Enter")
    expect(page.locator(".engine-io [role=alert]")).to_have_count(0)
    sodium = form.get_by_role("textbox", name="Urine sodium")
    sodium.fill("0")
    expect(sodium).to_have_attribute("aria-invalid", "true")
    for name, value in [("Urine sodium", "40"), ("Plasma sodium", "135"),
                        ("Urine creatinine", "5000"), ("Plasma creatinine", "300")]:
        form.get_by_role("textbox", name=name).fill(value)
    expect(page.get_by_text("Following form", exact=True)).to_be_visible()
    expect(form.locator('[data-result-state] [aria-live]')).to_contain_text("%")
    original = summary.input_value()
    assert original.startswith("FENa 1.78%") and "Reference: Espinel" in original
    assert re.search(r"clincalc \d+\.\d+\.\d+ \(fena\)", original)
    # H006: the playground can be ahead of a release with the same engine version.
    report = page.get_by_role("link", name="Report a problem").get_attribute("href")
    body = parse_qs(urlsplit(report).query)["body"][0]
    build = re.search(r"\(WASM\), build: (local|[0-9a-f]{40})\n", body)
    assert build and original.endswith(f"\nWeb build: {build.group(1)}")
    edited = original + "\nSynthetic review"
    summary.fill(edited)
    page.locator('nav a[href="#qrisk3"]').click()
    page.get_by_role("button", name="Stay here").click()
    expect(summary).to_have_value(edited)
    assert "#fena?" in page.url
    independent = dict(json.loads(request.input_value()), urine_sodium=20)
    request.fill(json.dumps(independent))
    run.click()
    expect(page.get_by_text("Independent JSON", exact=True)).to_be_visible()
    expect(page.locator(".engine-io pre")).to_contain_text("0.89")
    page.context.grant_permissions(["clipboard-read", "clipboard-write"], origin=base)
    copy.click()
    expect(page.get_by_text("Copied", exact=True)).to_be_visible()
    assert page.evaluate("navigator.clipboard.readText()") == edited
    sodium.fill("")
    expect(copy).to_have_count(0)
    expect(page.get_by_label("Outdated draft")).to_have_value(edited)
    sodium.fill("30")
    expect(copy).to_be_disabled()
    expect(summary).to_have_value(re.compile("^FENa 1.33%"))
    assert json.loads(request.input_value()) == independent
    page.get_by_role("button", name="Restore from form").click()
    expect(page.get_by_text("Following form", exact=True)).to_be_visible()
    assert json.loads(request.input_value())["urine_sodium"] == 30
    form.get_by_text("Discard previous draft").click()
    expect(copy).to_be_enabled()
    summary.fill("Second synthetic edit")
    reset = form.get_by_role("button", name="Reset the form")
    reset.click()
    page.get_by_role("button", name="Cancel").click()
    expect(summary).to_have_value("Second synthetic edit")
    reset.click()
    page.get_by_role("button", name="Reset and discard edits").click()
    expect(summary).to_have_count(0)
    expect(page.get_by_label("Outdated draft")).to_have_count(0)


def numeric_entry(page, base):
    page.goto(f"{base}/#fena?urine_creatinine_unit=umol_l&plasma_creatinine_unit=umol_l")
    form = page.locator(".calc-layout-form")
    state = form.locator("[data-result-state]")
    sodium = form.get_by_role("textbox", name="Urine sodium")
    for field, value in [("Plasma sodium", "135"), ("Urine creatinine", "5000"), ("Plasma creatinine", "300")]:
        form.get_by_role("textbox", name=field, exact=True).fill(value)
    page.context.grant_permissions(["clipboard-read", "clipboard-write"], origin=base)
    for value in ["<10", "-4", "1e2", "1,25", "40 mmol/L", "1\n2", "9007199254740993"]:
        sodium.fill("40")
        expect(state).to_have_attribute("data-result-state", "ready")
        page.evaluate("v => navigator.clipboard.writeText(v)", value)
        sodium.press("Control+a")
        sodium.press("Control+v")
        expect(sodium).to_have_value(value.replace("\n", " "))
        expect(sodium).to_have_attribute("aria-invalid", "true")
        expect(state).to_have_attribute("data-result-state", "incomplete")
        expect(page.get_by_text("Template", exact=True)).to_be_visible()
        expect(form.locator(".clipboard-preview")).to_have_count(0)
    sodium.fill("")
    sodium.press_sequentially("40.5")
    expect(state).to_have_attribute("data-result-state", "ready")
    assert json.loads(page.get_by_label("Request JSON").input_value())["urine_sodium"] == 40.5
    form.get_by_label("Paste-ready summary").fill("Synthetic edit")
    page.locator('nav a[href="#anc"]').click()
    page.get_by_role("button", name="Discard and leave").click()
    form.get_by_role("textbox", name="White cell count").fill("5")
    form.get_by_role("textbox", name="Neutrophils").fill("40")
    expect(state).to_have_attribute("data-result-state", "ready")
    bands = form.get_by_role("textbox", name="Band forms")
    bands.fill("<5")
    expect(state).to_have_attribute("data-result-state", "incomplete")
    bands.fill("")
    expect(state).to_have_attribute("data-result-state", "ready")
    bands.fill("1e2")
    form.get_by_role("button", name="Reset the form").click()
    page.get_by_role("button", name="Reset and discard edits").click()
    expect(bands).to_have_value("")
    expect(form.locator("[aria-invalid=true]")).to_have_count(0)
    # With no other inputs, this invalid optional value never reaches the
    # engine. It must still survive a cancelled reset.
    bands.fill("<5")
    reset = form.get_by_role("button", name="Reset the form")
    reset.click()
    page.get_by_role("dialog").get_by_role("button", name="Cancel").click()
    expect(bands).to_have_value("<5")
    bands.fill("")
    reset.click()
    expect(page.get_by_role("dialog")).to_have_count(0)


def diabetes_status(page, base):
    form = page.locator(".calc-layout-form")
    request = page.get_by_label("Request JSON")
    for name in ("qrisk3", "qfracture"):
        page.goto(f"{base}/#{name}")
        values = {"Age": "55", "Height": "170", "Weight": "70"}
        if name == "qrisk3":
            form.get_by_role("button", name="Go to age").click()
            age = form.get_by_role("textbox", name="Age", exact=True)
            expect(age).to_be_focused()
            age.fill("55.5")
            expect(age).to_have_attribute("aria-invalid", "true")
            age.fill("55")
            form.get_by_role("button", name="Go to sex").click()
            expect(form.get_by_role("radio", name="Female", exact=True)).to_be_focused()
            values.update({"Cholesterol / HDL ratio": "4", "Systolic BP": "120", "Systolic BP SD": "10"})
            for field, option in [("Ethnicity", "Indian"), ("Smoking", "Non-smoker")]:
                form.get_by_role("combobox", name=field).click()
                page.get_by_role("option", name=option, exact=True).click()
            form.get_by_text("Not known", exact=True).click()
        else:
            for group in ("Ethnicity", "Smoking", "Alcohol"):
                form.get_by_role("radiogroup", name=group).get_by_role("radio").first.check()
        form.get_by_text("Female", exact=True).click()
        for field, value in values.items():
            form.get_by_role("textbox", name=field, exact=True).fill(value)
        expect(form.locator("[data-result-state]")).to_have_attribute("data-result-state", "incomplete")
        for status in ("None", "Type 1", "Type 2"):
            form.get_by_role("radiogroup", name="Diabetes status").get_by_text(status, exact=True).click()
            expect(form.get_by_label("Paste-ready summary")).to_have_value(re.compile(f"Diabetes: {status}"))
            data = json.loads(request.input_value())
            assert (data["type1_diabetes"], data["type2_diabetes"]) == (status == "Type 1", status == "Type 2")
        if name == "qrisk3":
            expect(form.get_by_text("QRISK3 licence notice")).to_be_visible()
            expect(form.locator('[data-result-state] [aria-live]')).to_contain_text("%")
            page.set_viewport_size({"width": 1280, "height": 720})
            smoking = form.get_by_role("combobox", name="Smoking")
            smoking.click()
            page.get_by_role("option", name="Moderate smoker", exact=False).click()
            expect(smoking).to_have_value(re.compile("Moderate smoker"))
            assert smoking.evaluate("el => el.scrollWidth <= el.clientWidth")
            final_factor = form.get_by_role("checkbox").last
            final_factor.evaluate("el => el.scrollIntoView({block: 'center'})")
            final_factor.check()
            expect(form.locator(".score-value")).to_be_in_viewport(ratio=1)
            assert form.locator(".score-value").bounding_box()["y"] >= page.locator("header").first.bounding_box()["height"]
            page.set_viewport_size({"width": 1600, "height": 1000})
            data = json.loads(request.input_value())
        else:
            age = form.get_by_role("textbox", name="Age", exact=True)
            age.fill("95")
            expect(age).to_have_attribute("aria-invalid", "true")
            expect(form.get_by_label("Paste-ready summary")).to_have_count(0)
            age.fill("90")
            expect(form.get_by_label("Paste-ready summary")).to_have_value(re.compile("consider DXA"))
            data = json.loads(request.input_value())
        request.fill(json.dumps(dict(data, type1_diabetes=True)))
        request.press("Control+Enter")
        expect(page.locator(".engine-io [role=alert]")).to_contain_text("Choose one diabetes status")


def duke_iscvid_review(page, base):
    # H004: two positive S. aureus sets plus documented fever give possible
    # IE. Clearing the temperature must not silently change the classification.
    page.goto(f"{base}/#duke_iscvid")
    form = page.locator(".calc-layout-form")
    state = form.locator("[data-result-state]")
    summary = form.get_by_label("Paste-ready summary")
    review = form.get_by_role("checkbox", name=re.compile("^I have reviewed"))
    request = page.get_by_label("Request JSON")
    for group, option in [
        ("Pathologic evidence", "None"),
        ("Organism in positive blood cultures", "Staphylococcus aureus"),
        ("Other laboratory evidence (major)", "None"),
        ("Other microbiology (minor)", "None"),
        ("Echocardiography or cardiac CT", "None or non-qualifying"),
        ("FDG PET/CT", "None or non-qualifying"),
        ("Surgical inspection", "None or non-qualifying"),
        ("Auscultation", "None or non-qualifying"),
    ]:
        form.get_by_role("radiogroup", name=group, exact=True).get_by_text(option, exact=True).click()
    form.get_by_role("textbox", name="Positive blood-culture sets", exact=True).fill("2")
    temperature = form.get_by_role("textbox", name="Maximum documented temperature", exact=True)

    def unreviewed():
        expect(state).to_have_attribute("data-result-state", "incomplete")
        expect(summary).to_have_count(0)
        expect(review).not_to_be_checked()
        expect(page.get_by_text("Template", exact=True)).to_be_visible()

    unreviewed()
    temperature.fill("38.6")
    unreviewed()
    review.check()
    expect(summary).to_have_value(re.compile(r"possible IE \(1 major and 1 minor criterion\)"))
    assert json.loads(request.input_value())["maximum_documented_temperature_c"] == 38.6
    temperature.fill("")
    unreviewed()
    expect(review).to_have_accessible_name(re.compile("No valid temperature"))
    review.check()
    expect(summary).to_have_value(re.compile("rejected by criteria; IE not excluded"))
    expect(state).to_contain_text("IE not excluded")
    expect(state).not_to_contain_text("below_possible_clinical_criteria")
    expect(summary).to_have_value(re.compile("No valid temperature measurement documented"))
    assert json.loads(request.input_value())["maximum_documented_temperature_c"] is None
    temperature.fill(">38")
    expect(review).to_have_count(0)
    expect(summary).to_have_count(0)
    temperature.fill("")
    unreviewed()
    review.check()
    form.get_by_text("Previous infective endocarditis", exact=True).click()
    unreviewed()
    review.check()
    expect(summary).to_have_value(re.compile("possible IE"))


def sodium_change(page, base):
    # H004/H008: the potassium concentration can reverse the direction of
    # the prediction. A blank field must not imply potassium-free fluid.
    page.goto(f"{base}/#sodium_correction_rate")
    form = page.locator(".calc-layout-form")
    state = form.locator("[data-result-state]")
    summary = form.get_by_label("Paste-ready summary")
    for field, value in [("Weight", "70"), ("Current sodium", "120"),
                         ("Total-body-water fraction", "0.6"), ("Infusate sodium", "118")]:
        form.get_by_role("textbox", name=field, exact=True).fill(value)
    potassium = form.get_by_role("textbox", name="Infusate potassium", exact=True)
    expect(state).to_have_attribute("data-result-state", "incomplete")
    for value, result, badge in [("0", "-0.05", "Predicted fall"),
                                 ("2", "0", "No change predicted"),
                                 ("4", "+0.05", "Predicted rise")]:
        potassium.fill(value)
        expect(state.locator(".score-value")).to_have_text(result)
        expect(state).to_contain_text(badge)
        expect(summary).to_have_value(re.compile(rf"^Predicted serum sodium change {re.escape(result)} mmol/L per litre"))
        assert f"Infusate potassium {value} mmol/L" in summary.input_value()
        assert json.loads(page.get_by_label("Request JSON").input_value())["infusate_potassium_mmol_l"] == int(value)
    potassium.fill("")
    expect(summary).to_have_count(0)


def untouched_forms(page, base):
    """H004: opening a calculator must not assert negative findings."""
    page.goto(f"{base}/")
    catalogue = page.get_by_role("navigation")
    links = catalogue.get_by_role("link").filter(has_not=page.get_by_text("unavailable", exact=True))
    expect(links.first).to_be_visible()
    routes = links.evaluate_all("links => links.map(a => [a.hash, a.textContent.includes('JSON only')])")
    form = page.locator(".calc-layout-form")
    state = form.locator("[data-result-state]")
    for fragment, json_only in routes:
        page.goto(f"{base}/{fragment}")
        expect(catalogue.locator('a[aria-current="page"]')).to_have_attribute("href", fragment)
        if json_only:
            expect(form).to_contain_text("Form coming soon")
            expect(state).to_have_count(0)
        else:
            expect(state, fragment).to_have_attribute("data-result-state", "incomplete")
        expect(form.locator(".clipboard-preview"), fragment).to_have_count(0)
        expect(page.locator(".engine-io pre"), fragment).to_have_count(0)


def interpretation_safety(page, base):
    form = page.locator(".calc-layout-form")
    state = form.locator("[data-result-state]")
    summary = form.get_by_label("Paste-ready summary")
    review = form.get_by_role("checkbox", name=re.compile("^I have reviewed"))

    def fill(values):
        for field, value in values.items():
            form.get_by_role("textbox", name=field, exact=True).fill(str(value))

    def choose(group, label):
        form.get_by_role("radiogroup", name=group, exact=True).get_by_text(label, exact=True).click()

    def unreviewed():
        expect(review).not_to_be_checked()
        expect(state).to_have_attribute("data-result-state", "incomplete")
        expect(summary).to_have_count(0)
        expect(page.get_by_text("Template", exact=True)).to_be_visible()

    # H004: every one of these previously generated a summary on opening.
    for name in ("acmi", "alvarado", "canadian_cspine", "canadian_ct_head", "glasgow_imrie",
                 "hasbled", "kocher_criteria", "ottawa_ankle", "ottawa_knee", "ranson",
                 "rosier", "wells_dvt", "wells_pe", "nexus"):
        page.goto(f"{base}/#{name}")
        unreviewed()
        review.check()
        expect(summary).to_be_visible()
        if name == "acmi":
            assert json.loads(page.get_by_label("Request JSON").input_value()) == {"medications": []}
            form.get_by_placeholder("Search by drug name…").click()
            page.get_by_role("option", name="Alverine", exact=True).click()
            page.keyboard.press("Escape")
            unreviewed()
            review.check()
            expect(summary).to_have_value(re.compile("Alverine", re.I))
        if name == "canadian_cspine":
            form.get_by_text("Simple rear-end motor vehicle collision", exact=True).click()
            expect(review).to_have_count(0)
            expect(summary).to_have_count(0)
            form.get_by_text("Able to rotate 45 degrees left and right", exact=True).click()
            unreviewed()
            review.check()
            expect(summary).to_be_visible()
            danger = form.get_by_text("Dangerous mechanism", exact=True)
            danger.click()
            unreviewed()
            danger.click()
            expect(review).to_have_count(0)
            expect(form.get_by_role("radio", checked=True)).to_have_count(0)
        if name == "hasbled":
            expect(summary).to_have_value(re.compile("recommends ORBIT"))
        if name == "wells_pe":
            expect(form).to_contain_text("A tie does not count")
            expect(form).to_contain_text("more than 3 days")
        if name == "wells_dvt":
            expect(form).to_contain_text("at least 3 cm")
    expect(summary).to_have_value(re.compile("Injuries were missed"))
    review.uncheck()
    unreviewed()
    review.check()
    tenderness = form.get_by_role("checkbox", name=re.compile("Posterior midline"))
    tenderness.check()
    unreviewed()
    tenderness.uncheck()
    unreviewed()
    review.focus()
    page.keyboard.press("Space")
    expect(summary).to_be_visible()
    form.get_by_role("button", name="Reset the form").click()
    page.get_by_role("button", name="Reset and discard edits").click()
    unreviewed()

    for name in ("caprini", "centor", "timi", "padua", "cha2ds2_va", "cha2ds2vasc"):
        page.goto(f"{base}/#{name}")
        if name == "caprini":
            choose("Age", "40 or under (0)")
        else:
            fill({"Age": 65})
        if name == "cha2ds2vasc":
            choose("Sex", "Male")
        unreviewed()
        review.check()
        expect(summary).to_be_visible()
        if name == "cha2ds2vasc":
            expect(summary).to_have_value(re.compile("NICE recommends ORBIT"))
        if name == "centor":
            # NICE NG84: swelling without exudate must not change Centor 2 to 3.
            fill({"Age": 25})
            for label in ("Tonsillar swelling", "Temperature above 38 °C", "No cough"):
                form.get_by_text(label, exact=True).click()
            unreviewed()
            review.check()
            expect(summary).to_have_value(re.compile(r"^McIsaac raw points 3 \(Centor 2/4\)"))
            expect(summary).to_have_value(re.compile("Tonsillar swelling"))
            expect(state).to_contain_text("Centor: 2 / 4")
            request = json.loads(page.get_by_label("Request JSON").input_value())
            assert request["tonsillar_swelling"] is True and request["tonsillar_exudate"] is False
            form.get_by_text("Tonsillar exudate", exact=True).click()
            unreviewed()
            review.check()
            expect(summary).to_have_value(re.compile(r"^McIsaac raw points 3 \(Centor 3/4\)"))
        if name == "cha2ds2_va":
            # ESC 2024 section 6 and Table 10: sex modifies risk but adds no points.
            expect(form).to_contain_text("age-dependent stroke risk modifier")
            expect(form).to_contain_text("Current antihypertensive treatment")
            expect(form).to_contain_text("at least two occasions")
            expect(form).to_contain_text("glucose-lowering")
            expect(summary).to_have_value(re.compile(r"^CHA₂DS₂-VA score 1 / 8.*should be considered", re.S))
            assert "sex" not in json.loads(page.get_by_label("Request JSON").input_value())
            form.get_by_text("Chronic heart failure (+1)", exact=True).click()
            unreviewed()
            review.check()
            expect(summary).to_have_value(re.compile("LVEF of 40% or less"))
            expect(summary).to_have_value(re.compile(r"^CHA₂DS₂-VA score 2 / 8.*is recommended", re.S))
        if name == "timi":
            fill({"Age": 60})
            unreviewed()

    page.goto(f"{base}/#chalice")
    fill({"Age": 8})
    choose("Glasgow Coma Scale", "15")
    form.get_by_text("3 or more discrete episodes of vomiting after the injury", exact=True).click()
    unreviewed()
    review.check()
    expect(summary).to_have_value(re.compile("CHALICE positive.*observation", re.S))

    # H013: check the text that can be copied, as well as the headline.
    page.goto(f"{base}/#heart")
    fill({"Age": 40})
    choose("History", "Slightly suspicious (0)")
    choose("ECG", "Normal (0)")
    choose("Risk factors", "None known (0)")
    choose("Initial troponin", "More than 3 times the normal limit (2)")
    expect(summary).to_have_value(re.compile(r"^HEART score 2 .*cannot establish safe discharge", re.S))
    expect(state).not_to_contain_text("Supports discharge")
    page.goto(f"{base}/#fib4")
    fill({"Age": 25, "AST": 40, "ALT": 25, "Platelets": 200})
    expect(summary).to_have_value(re.compile("low under age 35"))
    expect(state).not_to_contain_text("Cut-offs applied")
    fill({"Age": 50, "AST": 26, "Platelets": 201})
    expect(state.locator(".score-value")).to_have_text("1.29")
    fill({"Platelets": 200})
    expect(summary).to_have_value(re.compile(r"1\.3 \(indeterminate"))
    # H006/H008: the A/G result is dimensionless. Rounding the value or
    # globulin again in the form can contradict the engine's grouping.
    for unit, total, albumin, globulin, ratio in [
        ("g/L", 70, 34.99, "35.01", "0.999"),
        ("g/dL", 7, 5.001, "1.999", "2.502"),
    ]:
        page.goto(f"{base}/#ag_ratio?unit={unit}")
        fill({"Total protein": total, "Albumin": albumin})
        expect(state.locator(".score-value")).to_have_text(ratio)
        expect(state).to_contain_text(f"Globulin: {globulin} {unit}")
        expect(summary).to_have_value(re.compile(rf"^A/G ratio {re.escape(ratio)}\n"))
        assert f"Globulin {globulin} {unit}" in summary.input_value()
        assert "laboratory" in summary.input_value()
    page.goto(f"{base}/#gleason")
    for group in ("Primary pattern", "Secondary pattern"):
        choose(group, "3")
    expect(summary).to_have_value(re.compile("PSA and clinical stage"))
    expect(summary).not_to_have_value(re.compile("low risk"))
    page.goto(f"{base}/#bode")
    fill({"BMI (B)": 19, "FEV1 (O)": 25, "Six-minute walk distance (E)": 120})
    form.get_by_text("mMRC 4", exact=False).first.click()
    expect(summary).to_have_value(re.compile("quartile 7-10"))
    expect(summary).not_to_have_value(re.compile(r"% 4-year survival"))
    page.goto(f"{base}/#qrisk3")
    fill({"Age": 63, "Height": 178, "Weight": 80, "Systolic BP": 172,
          "Systolic BP SD": 0, "Cholesterol / HDL ratio": 4})
    for field, option in (("Ethnicity", "White or not stated"), ("Smoking", "Non-smoker")):
        form.get_by_role("combobox", name=field).click()
        page.get_by_role("option", name=option, exact=True).click()
    choose("Townsend score known?", "Not known")
    choose("Sex", "Female")
    choose("Diabetes status", "None")
    expect(summary).to_have_value(re.compile(r"^QRISK3 10-year CVD risk: 9\.96%"))
    expect(state.locator(".score-value")).to_have_text("9.96")
    expect(summary).to_have_value(re.compile("Zero BP SD assumes identical readings"))
    fill({"Systolic BP SD": 9})
    expect(state.locator(".score-value")).to_have_text("10.7")
    fill({"Systolic BP": 0})
    expect(summary).to_have_count(0)
    fill({"Systolic BP": 172, "Cholesterol / HDL ratio": 0.9})
    expect(summary).to_have_count(0)
    fill({"Cholesterol / HDL ratio": 4})
    choose("Diabetes status", "Type 1")
    expect(summary).to_have_value(re.compile("advises against risk scoring"))
    expect(state).to_contain_text("Outside NICE risk scoring")

    # H008, H013: the summary and both tiles must retain the engine's precision.
    page.goto(f"{base}/#qfracture")
    for group in ("Ethnicity", "Smoking", "Alcohol", "Diabetes status", "Sex"):
        form.get_by_role("radiogroup", name=group, exact=True).get_by_role("radio").first.check()
    fill({"Age": 90, "Height": 170, "Weight": 56.1})
    expect(state.locator(".score-value")).to_have_text("13.98")
    expect(state).to_contain_text("Hip fracture, 10 years: 14.03%")
    expect(summary).to_have_value(re.compile(r"^QFracture-2012: .*13\.98%, hip fracture 14\.03%.*inconsistent", re.S))
    fill({"Age": 71, "Weight": 71.3})
    for label in ("History of falls", "Dementia", "Resident of a care or nursing home"):
        form.get_by_text(label, exact=True).click()
    expect(state.locator(".score-value")).to_have_text("9.97")
    expect(state).to_contain_text("Hip fracture, 10 years: 9.97%")
    expect(summary).to_have_value(re.compile(r"^QFracture-2012: .*9\.97%, hip fracture 9\.97%"))
    expect(summary).not_to_have_value(re.compile("inconsistent"))

    page.goto(f"{base}/#lund_browder")
    fill({"Age": 2, "Head": 1})
    form.get_by_role("button", name="Mark empty regions unburned (0)").click()
    expect(summary).to_have_value(re.compile("paediatric burns protocol"))
    expect(summary).not_to_have_value(re.compile("Parkland"))

    page.goto(f"{base}/#parkland")
    fill({"Age": 35, "Weight": 70, "Burn area": 40})
    expect(summary).to_have_value(re.compile(r"^Parkland historical estimate: 11200 mL in 24 hours from injury"))
    expect(summary).not_to_have_value(re.compile("mL/h"))
    expect(state).to_contain_text("elapsed time, fluid already given")

    page.goto(f"{base}/#heparin_nomogram")
    choose("Calculation", "Adjust from an aPTT result")
    fill({"Weight": 80, "aPTT ratio": 3.5, "Current infusion rate": 18})
    expect(state).to_contain_text("Rate after 60-minute hold")
    expect(summary).to_have_value(re.compile(r"^Historical heparin nomogram: Rate after 60-minute hold"))
    expect(summary).to_have_value(re.compile(r"hold for 60 minutes.*1200 units/hr"))
    fill({"Current infusion rate": 1})
    expect(state).to_have_attribute("data-result-state", "error")
    expect(state).to_contain_text("no positive rate")
    expect(summary).to_have_count(0)
    fill({"Current infusion rate": 18, "aPTT ratio": 1.1})
    expect(summary).to_have_value(re.compile(r"^Historical heparin nomogram: Rate with rebolus"))

    for name in ("braden", "findrisc", "cage"):
        page.goto(f"{base}/#{name}")
        groups = form.get_by_role("radiogroup")
        expect(groups).to_have_count({"braden": 6, "findrisc": 6, "cage": 4}[name])
        for group in groups.all():
            group.get_by_role("radio").nth(1 if name == "cage" else 0).check()
        if name == "findrisc":
            fill({"Age": 40, "BMI": 24, "Waist circumference": 90})
            expect(summary).to_have_value(re.compile(r"^FINDRISC 7 / 26 \(Slightly elevated risk; approximately 1 in 25"))
            expect(summary).to_have_value(re.compile("Current or past regular medication"))
            form.get_by_text("Grandparent, aunt, uncle or first cousin only (3)", exact=True).click()
            expect(summary).to_have_value(re.compile(r"^FINDRISC 10 / 26.*first cousin", re.S))
            assert json.loads(page.get_by_label("Request JSON").input_value())["family_history"] == "second_degree"
        elif name == "braden":
            expect(summary).to_have_value(re.compile("individualise prevention"))
            expect(summary).not_to_have_value(re.compile("q1-2h"))
        else:
            expect(summary).to_have_value(re.compile("Performance varies by setting"))


def run(page, base):
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    external = []
    page.on("request", lambda req: external.append(req.url) if not req.url.startswith(base + "/") else None)
    untouched_forms(page, base)
    feverpain_review(page, base)
    navigation(page, base)
    independent_json_and_summary(page, base)
    numeric_entry(page, base)
    diabetes_status(page, base)
    duke_iscvid_review(page, base)
    sodium_change(page, base)
    interpretation_safety(page, base)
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

    summary = form.get_by_label("Paste-ready summary")
    goto("anc")
    fill({"White cell count": "2.5", "Neutrophils": "25.3"})
    expect(state.locator(".score-value")).to_have_text("633")
    expect(summary).to_have_value(re.compile(r"^ANC 633 cells/µL .*CTCAE grade 3"))
    fill({"Neutrophils": "19.99"})
    expect(state.locator(".score-value")).to_have_text("499.75")
    expect(summary).to_have_value(re.compile(r"^ANC 499\.75 cells/µL \(0\.49975 x10⁹/L\) - CTCAE grade 4"))

    goto("ascvd")
    choose("Sex", "Male")
    choose("Coefficient set", "White")
    fill({"Age": "51", "Total cholesterol": "213", "HDL cholesterol": "50", "Systolic BP": "180"})
    expect(state.locator(".score-value")).to_have_text("7.47")
    expect(summary).to_have_value(re.compile(r"^10-year ASCVD risk 7\.47% \(borderline"))

    goto("holliday_segar")
    fill({"Weight": "15"})
    expect(state.locator(".score-value")).to_have_text("52.1")
    expect(summary).to_have_value(re.compile(r"52\.1 mL/h \(1250 mL/24h\)"))
    expect(form).not_to_contain_text("4-2-1")

    goto("charlson")
    fill({"Age": "70"})
    choose("Include the age adjustment", "Yes")
    expect(summary).to_have_count(0)
    form.get_by_role("checkbox", name=re.compile("^I have reviewed")).check()
    expect(state.locator(".score-value")).to_have_text("3")
    expect(summary).not_to_have_value(re.compile(r"\d+%"))

    goto("psi_port")
    fill({"Age": "10"})
    choose("Sex", "Male (age)")
    expect(state.locator(".score-value")).to_have_count(0)
    fill({"Age": "50"})
    form.get_by_text("Nursing-home resident", exact=False).first.click()
    expect(summary).to_have_count(0)
    form.get_by_role("checkbox", name=re.compile("^I have reviewed")).check()
    expect(summary).to_have_value(re.compile(r"^PSI/PORT class I \(step 1\)"))
    expect(summary).to_have_value(re.compile("cannot determine admission"))
    expect(form.get_by_text("Yes", exact=True)).to_have_count(0)
    fill({"Age": "51"})
    expect(form.get_by_text("Yes", exact=True)).to_have_count(7)
    expect(state.locator(".score-value")).to_have_count(0)

    goto("qtc")
    fill({"QT interval": "323", "Heart rate": "144"})
    expect(state.locator(".score-value")).to_have_text("500.39")
    expect(summary).to_have_value(re.compile(r"^QTc \(Bazett\) 500\.39 ms"))

    goto("rockall")
    fill({"Age": "40", "Systolic BP": "100", "Heart rate": "100"})
    choose("Comorbidity", "Nil major (0)")
    expect(state.locator(".score-value")).to_have_text("1")
    expect(summary).to_have_value(re.compile(r"^Rockall 1 \(pre-endoscopy\)"))
    expect(summary).not_to_have_value(re.compile("early discharge"))
    fill({"Age": "15"})
    expect(summary).to_have_count(0)
    fill({"Age": "16"})
    form.get_by_role("switch", name="Endoscopy performed").check()
    choose("Endoscopic diagnosis", "All other diagnoses (1)")
    expect(summary).to_have_count(0)
    choose("Major stigmata of recent haemorrhage", "No")
    expect(summary).to_have_value(re.compile("poor performance for predicting rebleeding"))
    expect(summary).to_have_value(re.compile("Major stigmata of recent haemorrhage: no"))

    goto("serum_osmolality")
    fill({"Sodium": "140", "Glucose": "5", "Urea": "5", "Measured osmolality": "300"})
    expect(summary).to_have_value(re.compile(r"gap 10 mOsm/kg \(not elevated\)"))
    fill({"Measured osmolality": "300.01"})
    expect(summary).to_have_value(re.compile(r"gap 10\.01 mOsm/kg \(elevated\)"))
    expect(state).to_contain_text("osmolar gap 10.01 mOsm/kg")

    goto("npi")
    fill({"Invasive tumour size": "2"})
    choose("Lymph node stage", "2 - 1 to 3 positive nodes")
    choose("Histological grade", "Grade 2 - moderately differentiated")
    expect(summary).to_have_value(re.compile(r"^NPI 4\.40 \(Moderate I prognostic group\)"))
    expect(summary).not_to_have_value(re.compile(r"\d+%"))

    # A preselected default is already a unit, even with no bookmark.
    goto("ukeld")
    fill({"Creatinine": "90", "Total bilirubin": "20"})
    choose("Creatinine unit", "mg/dL")
    expect(form.get_by_role("textbox", name="Creatinine", exact=True)).to_have_value("")
    expect(form.get_by_role("textbox", name="Total bilirubin")).to_have_value("20")

    # A single selector can own several measurements.
    goto("ldl_cholesterol?unit=mmol/L")
    fill({"Total cholesterol": "5", "HDL cholesterol": "1", "Triglycerides": "2"})
    form.get_by_role("radiogroup", name="Unit").locator('input[value="mg/dL"]').check()
    for field in form.get_by_role("textbox").all():
        expect(field).to_have_value("")

    goto("das28?marker=esr")
    fill({"Tender joints": "3", "Swollen joints": "2", "ESR": "20", "Patient global health": "40"})
    expect(state).to_have_attribute("data-result-state", "ready")
    choose("Marker used", "CRP (DAS28-CRP)")
    expect(form.get_by_role("textbox", name="CRP", exact=True)).to_have_value("")
    expect(form.get_by_role("textbox", name="Tender joints")).to_have_value("3")
    expect(state).to_have_attribute("data-result-state", "incomplete")

    goto("fena")
    fill({"Urine sodium": "40", "Plasma sodium": "135", "Urine creatinine": "5", "Plasma creatinine": "300"})
    choose("Urine creatinine unit", "mmol/L")
    expect(state).to_have_attribute("data-result-state", "incomplete")
    choose("Plasma creatinine unit", "µmol/L")
    expect(state).to_have_attribute("data-result-state", "ready")
    expect(state.locator(".score-value")).to_have_text("1.78")
    data = json.loads(request.input_value())
    assert data["urine_creatinine_unit"] == "mmol_l"
    assert data["plasma_creatinine_unit"] == "umol_l"
    python_example(page, data)
    fill({"Urine sodium": "69.93", "Plasma sodium": "140", "Urine creatinine": "10", "Plasma creatinine": "200"})
    expect(state.locator(".score-value")).to_have_text("0.999")
    expect(summary).to_have_value(re.compile(r"^FENa 0\.999%"))
    expect(summary).to_have_value(re.compile("cannot establish the cause"))
    expect(summary).not_to_have_value(re.compile("Consider FEUrea"))

    goto("feurea")
    fill({"Urine urea": "100", "Plasma urea": "28", "Urine creatinine": "10", "Plasma creatinine": "250"})
    choose("Urine urea unit", "Urea mmol/L")
    choose("Plasma urea unit", "Urea nitrogen mg/dL")
    choose("Urine creatinine unit", "mmol/L")
    choose("Plasma creatinine unit", "µmol/L")
    expect(state.locator(".score-value")).to_have_text("25.0")
    fill({"Urine urea": "139.96"})
    expect(state.locator(".score-value")).to_have_text("34.99")
    expect(summary).to_have_value(re.compile(r"^FEUrea 34\.99%"))
    expect(summary).to_have_value(re.compile("Loop diuretics"))
    expect(summary).not_to_have_value(re.compile("less affected"))
    fill({"Urine urea": "140"})
    expect(state.locator(".score-value")).to_have_text("35.0")
    expect(summary).to_have_value(re.compile("indeterminate"))

    goto("map")
    fill({"Systolic BP": "90", "Diastolic BP": "52.485"})
    expect(state.locator(".score-value")).to_have_text("64.99")
    expect(state.get_by_text("Below 65 mmHg", exact=True)).to_be_visible()
    fill({"Diastolic BP": "52.5"})
    expect(state.locator(".score-value")).to_have_text("65.0")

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
    form.get_by_role("button", name="Today", exact=True).click()
    form.get_by_role("button", name="Reset the form").click()
    page.get_by_role("button", name="Reset and discard edits").click()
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
    expect(state.locator(".score-value")).to_have_text("3")
    assert json.loads(request.input_value())["responses"] == [0] * 9 + [3]
    expect(state.get_by_text("Item 10", exact=False).first).to_be_visible()
    settings_links(page, base)
    review_cases(page, base)
    assert not external, external
    assert not errors, errors


with ThreadingHTTPServer(("127.0.0.1", 0), partial(QuietHandler, directory=sys.argv[1])) as server:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path="/usr/bin/chromium")
        run(browser.new_page(viewport={"width": 1600, "height": 1000}), f"http://127.0.0.1:{server.server_port}")
        print("PASS: untouched forms, interpretation and checklist review, reset protection, keyboard navigation, drafts, independent JSON, diabetes status, Python, units, MAP, dates, EPDS, bookmarks, synthetic cases and issue drafts")
    server.shutdown()
