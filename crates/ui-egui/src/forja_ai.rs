//! ForjaCAD: "Create with AI". The user describes a part or an assembly, copies a ready prompt to
//! any AI chat, and pastes back the JSON it answers with. The JSON is a list of engine commands
//! (`{"commands": [...]}`, the same form as the files in `examples/`), run here as
//! `engine.script` runs it: step by step, stopping at the first step that fails.
//!
//! Nothing here talks to a network: the prompt goes out through the clipboard and the answer comes
//! back through the text box.

use serde_json::{Value, json};

use crate::SolveApp;

#[derive(Clone, Default)]
struct State {
    open: bool,
    request: String,
    answer: String,
    new_design: bool,
    message: Option<(bool, String)>,
    initialised: bool,
}

fn state_id() -> egui::Id {
    egui::Id::unique("forja_ai_state")
}

fn pt() -> bool {
    solidcraft_ui_text::language().starts_with("pt")
}

fn t(pt_text: &'static str, en_text: &'static str) -> &'static str {
    if pt() { pt_text } else { en_text }
}

/// The File menu's row label.
pub(crate) fn menu_label() -> &'static str {
    t("Criar peça ou montagem com IA…", "Create a part or assembly with AI…")
}

static OPEN_ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Asks for the window on the next frame (the File menu runs without the egui context).
pub(crate) fn request_open() {
    OPEN_ASKED.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Opens the window.
pub(crate) fn open(ctx: &egui::Context) {
    ctx.data_mut(|d| {
        let s = d.get_temp_mut_or_default::<State>(state_id());
        s.open = true;
        if !s.initialised {
            s.new_design = true;
            s.initialised = true;
        }
    });
}

/// The prompt to paste into an AI chat, with the user's request in it.
pub(crate) fn prompt(request: &str) -> String {
    let request = request.trim();
    let language = if pt() { "Brazilian Portuguese" } else { "English" };
    format!(
        r##"You are a CAD assistant for ForjaCAD, a parametric 3D CAD program. Turn my request into a JSON script that ForjaCAD runs to build the model.

MY REQUEST:
"""
{request}
"""

ANSWER FORMAT
- Answer with ONE JSON object and nothing else: no explanation, no comments, no Markdown fences.
- The object is {{"commands": [ ... ]}}. Each step is {{"command": "<id>", "params": {{ ... }}}}. The steps run in order.
- Use only the commands listed below, with exactly these parameter names.
- Body, sketch, feature and component names you invent should be short and in {language}.

UNITS AND AXES
- Lengths are millimetres. A number is mm; a string can be an expression with units or parameter names ("20 mm", "width / 2", "45 deg").
- Z is up. The XY plane is the ground. Points are [x, y, z].

COMMANDS
Parameters (optional to use, but handy for sizes the user may change later):
- parameters.add {{"name": "width", "expression": "60 mm"}}

Primitive solids (the most reliable way to build shapes):
- solid.box {{"length": X size, "width": Y size, "height": Z size, "corner": [x, y, z] (minimum corner) OR "center": [x, y, z], "operation": "new"|"join"|"cut", "targets": ["Body"] (bodies a join/cut acts on), "body_name": "Name"}}
- solid.cylinder {{"radius" OR "diameter", "height", "base": [x, y, z] (centre of the bottom face), "axis": "X"|"Y"|"Z"|[x, y, z], "operation", "targets", "body_name"}}
- solid.sphere {{"radius" OR "diameter", "center": [x, y, z], "operation", "targets", "body_name"}}

Sketch and extrude (for any outline):
- sketch.create {{"plane": "XY", "offset": height of the plane above Z=0, "name": "Name"}} (prefer the XY plane; sketch points are [x, y])
- sketch.line {{"points": [[x, y], ...], "closed": true}} (a closed polygon)
- sketch.rectangle.two_point {{"p0": [x, y], "p1": [x, y]}}
- sketch.rectangle.center {{"center": [x, y], "corner": [x, y]}}
- sketch.rectangle.rounded {{"p0": [x, y], "p1": [x, y], "radius": r}}
- sketch.circle.center {{"center": [x, y], "radius": r}} (or "diameter")
- sketch.arc.three_point {{"start": [x, y], "through": [x, y], "end": [x, y]}}
- sketch.finish {{}} (always close a sketch before extruding it)
- solid.extrude {{"sketch": "Sketch name", "distance": d, "direction": "positive"|"negative", "operation": "new"|"join"|"cut", "body_name": "Name"}} (extrudes every closed region of the sketch along +Z or -Z)

Changing bodies:
- solid.move {{"bodies": ["Body"], "translate": [dx, dy, dz], "axis": [x, y, z], "angle": "30 deg", "copy": true|false}}
- solid.combine {{"target": "Body", "tools": ["Other"], "operation": "join"|"cut"|"intersect"}}
- solid.hole {{"position": [x, y, z] (on a face), "direction": [0, 0, -1], "diameter": d, "depth": d, "type": "simple", "name": "Name"}}
- solid.fillet {{"edges": [[x, y, z], ...] (a point on each edge), "radius": r, "body": "Body"}}
- solid.chamfer {{"edges": [[x, y, z], ...], "distance": d}}
- solid.shell {{"faces": [[x, y, z]] (a point on each face to open), "thickness": t}}
- solid.pattern.rectangular {{"features": ["Feature name"], "dir1": [1, 0, 0], "count1": n, "spacing1": d, "dir2": [0, 1, 0], "count2": n, "spacing2": d}}

Look:
- appearance.assign {{"bodies": ["Body"], "color": "#RRGGBB"}}

Assemblies (several parts):
- component.create {{"name": "Part name"}} (creates the component and makes it active: the bodies made next belong to it)
- component.activate {{"component": "root"}} (go back to the top level before creating the next component)
- appearance.assign {{"components": ["Part name"], "color": "#RRGGBB"}}

RULES FOR A GOOD RESULT
- Work out every coordinate yourself so the pieces touch or overlap where they must join; a join or cut only works on bodies that touch.
- Prefer primitives plus join/cut. Give every body a body_name and refer to bodies only by those names.
- For fillets, chamfers, holes and shells, the points must lie exactly on the edge or face you mean. If unsure, leave them out.
- Keep the model realistic in size, and use parameters.add for the main dimensions.

EXAMPLE (a plate with two holes and a boss):
{{"commands": [
  {{"command": "parameters.add", "params": {{"name": "thickness", "expression": "8 mm"}}}},
  {{"command": "solid.box", "params": {{"length": 80, "width": 50, "height": "thickness", "corner": [0, 0, 0], "body_name": "Plate"}}}},
  {{"command": "solid.cylinder", "params": {{"diameter": 8, "height": 20, "base": [12, 25, -5], "operation": "cut", "targets": ["Plate"]}}}},
  {{"command": "solid.cylinder", "params": {{"diameter": 8, "height": 20, "base": [68, 25, -5], "operation": "cut", "targets": ["Plate"]}}}},
  {{"command": "sketch.create", "params": {{"plane": "XY", "offset": "thickness", "name": "Boss"}}}},
  {{"command": "sketch.circle.center", "params": {{"center": [40, 25], "diameter": 24}}}},
  {{"command": "sketch.finish", "params": {{}}}},
  {{"command": "solid.extrude", "params": {{"sketch": "Boss", "distance": 14, "operation": "join"}}}},
  {{"command": "appearance.assign", "params": {{"bodies": ["Plate"], "color": "#9AA4B2"}}}}
]}}

Now answer with the JSON for my request."##
    )
}

/// The command list inside an AI answer: the JSON object (or bare array) found in the text, with
/// any Markdown fence or words around it left out.
pub(crate) fn parse_answer(text: &str) -> Result<Value, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err(t("Cole aqui a resposta da IA.", "Paste the AI's answer here.").into());
    }
    let candidates = [(text.find('{'), text.rfind('}')), (text.find('['), text.rfind(']'))];
    let mut last_error = None;
    for (start, end) in candidates {
        let (Some(start), Some(end)) = (start, end) else { continue };
        if end <= start {
            continue;
        }
        match serde_json::from_str::<Value>(&text[start..=end]) {
            Ok(Value::Array(steps)) => return check(json!({"commands": steps})),
            Ok(v @ Value::Object(_)) if v.get("commands").is_some_and(Value::is_array) => return check(v),
            Ok(Value::Object(o)) => {
                // Some AIs nest the list one level down ({"model": {"commands": [...]}}).
                if let Some(inner) = o.values().find(|v| v.get("commands").is_some_and(Value::is_array)) {
                    return check(inner.clone());
                }
                last_error = Some(t("O JSON não tem a lista \"commands\".", "The JSON has no \"commands\" list.").to_string());
            }
            Ok(_) => {}
            Err(e) => last_error = Some(format!("{} {e}", t("JSON inválido:", "Invalid JSON:"))),
        }
    }
    Err(last_error.unwrap_or_else(|| t("Não encontrei JSON na resposta.", "No JSON found in the answer.").into()))
}

fn check(v: Value) -> Result<Value, String> {
    let steps = v.get("commands").and_then(Value::as_array).map_or(0, Vec::len);
    if steps == 0 {
        return Err(t("A lista \"commands\" está vazia.", "The \"commands\" list is empty.").into());
    }
    if steps > 2000 {
        return Err(t("A resposta tem passos demais (mais de 2000).", "The answer has too many steps (over 2000).").into());
    }
    Ok(v)
}

/// Builds the model the answer describes, in a new design when `new_design`. Returns how many
/// steps ran.
fn build(app: &mut SolveApp, script: &Value, new_design: bool) -> Result<usize, String> {
    let steps = script.get("commands").and_then(Value::as_array).cloned().unwrap_or_default();
    // A new design is a step of its own: a script cannot switch designs part way.
    let steps: Vec<Value> =
        steps.into_iter().filter(|s| !s.get("command").and_then(Value::as_str).is_some_and(|c| c.eq_ignore_ascii_case("file.new"))).collect();
    if new_design {
        let name = if pt() { "Peça da IA" } else { "AI part" };
        crate::control::execute(app, "file.new", json!({"name": name}))?;
    }
    let count = steps.len();
    crate::control::run_script(app, &json!({"commands": steps}))?;
    let _ = crate::control::execute(app, "view.fit", json!({}));
    Ok(count)
}

/// Draws the window while it is open.
pub(crate) fn window(app: &mut SolveApp, ctx: &egui::Context) {
    if OPEN_ASKED.swap(false, std::sync::atomic::Ordering::Relaxed) {
        open(ctx);
    }
    let mut s = ctx.data(|d| d.get_temp::<State>(state_id())).unwrap_or_default();
    if !s.open {
        return;
    }
    let mut open = true;
    let mut run = false;
    egui::Window::new(t("Criar com IA", "Create with AI"))
        .id(egui::Id::unique("forja_ai_window"))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(520.0)
        .max_height(ctx.content_rect().height() - 80.0)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
                ui.label(egui::RichText::new(t("1. Descreva a peça ou montagem", "1. Describe the part or assembly")).strong());
                ui.add(
                    egui::TextEdit::multiline(&mut s.request)
                        .hint_text(t(
                            "Ex.: suporte em L de 60 × 40 mm, 5 mm de espessura, com dois furos de 6 mm e cantos arredondados",
                            "E.g. an L bracket 60 × 40 mm, 5 mm thick, with two 6 mm holes and rounded corners",
                        ))
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.label(egui::RichText::new(t("2. Copie o prompt e cole em qualquer IA", "2. Copy the prompt and paste it into any AI")).strong());
                ui.label(t(
                    "Funciona com ChatGPT, Gemini, Claude, DeepSeek, Copilot e outras. A IA devolve um JSON.",
                    "Works with ChatGPT, Gemini, Claude, DeepSeek, Copilot and others. The AI answers with JSON.",
                ));
                let ready = !s.request.trim().is_empty();
                let copy = ui.add_enabled(ready, egui::Button::new(t("Copiar prompt", "Copy prompt")).min_size(egui::vec2(160.0, 30.0)));
                if copy.clicked() {
                    ui.ctx().copy_text(prompt(&s.request));
                    s.message = Some((
                        true,
                        t("Prompt copiado. Cole na IA e traga a resposta.", "Prompt copied. Paste it into the AI and bring back its answer.").into(),
                    ));
                }
                ui.add_space(6.0);
                ui.label(egui::RichText::new(t("3. Cole aqui o JSON que a IA devolveu", "3. Paste the JSON the AI answered with")).strong());
                ui.add(
                    egui::TextEdit::multiline(&mut s.answer)
                        .code_editor()
                        .hint_text("{\"commands\": [ ... ]}")
                        .desired_rows(8)
                        .desired_width(f32::INFINITY),
                );
                ui.checkbox(&mut s.new_design, t("Criar em um projeto novo", "Build it in a new design"));
                ui.horizontal(|ui| {
                    let can = !s.answer.trim().is_empty();
                    let build_button = egui::Button::new(egui::RichText::new(t("Criar no ForjaCAD", "Build in ForjaCAD")).strong())
                        .min_size(egui::vec2(180.0, 30.0));
                    if ui.add_enabled(can, build_button).clicked() {
                        run = true;
                    }
                    if ui.button(t("Limpar", "Clear")).clicked() {
                        s.answer.clear();
                        s.message = None;
                    }
                });
                if let Some((good, text)) = &s.message {
                    let colour = if *good { ui.visuals().text_color() } else { ui.visuals().error_fg_color };
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(text).color(colour));
                }
            });
        });
    if run {
        s.message = Some(match parse_answer(&s.answer).and_then(|script| build(app, &script, s.new_design)) {
            Ok(n) => (true, format!("{} {n} {}", t("Pronto:", "Done:"), t("passos executados.", "steps ran."))),
            Err(e) => (
                false,
                format!(
                    "{} {e}\n{}",
                    t("Não deu certo:", "That did not work:"),
                    t(
                        "Os passos antes do erro ficaram no modelo. Você pode mandar a mensagem de erro para a IA e pedir para ela corrigir o JSON.",
                        "The steps before the error stay in the model. You can send the error to the AI and ask it to fix the JSON.",
                    )
                ),
            ),
        });
    }
    s.open = open;
    ctx.data_mut(|d| d.insert_temp(state_id(), s));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_found_inside_fences_and_words() {
        let fenced =
            "Here you go:\n```json\n{\"commands\": [{\"command\": \"solid.box\", \"params\": {\"length\": 1, \"width\": 1, \"height\": 1}}]}\n```";
        assert_eq!(parse_answer(fenced).unwrap()["commands"].as_array().unwrap().len(), 1);
        let bare = "[{\"command\": \"solid.sphere\", \"params\": {\"radius\": 2}}]";
        assert_eq!(parse_answer(bare).unwrap()["commands"][0]["command"], "solid.sphere");
        assert!(parse_answer("no json here").is_err());
        assert!(parse_answer("{\"commands\": []}").is_err());
    }

    #[test]
    fn the_prompts_own_example_builds() {
        let text = prompt("x");
        let example = &text[text.find("EXAMPLE").unwrap()..text.find("Now answer").unwrap()];
        let script = parse_answer(example).unwrap();
        let mut app = crate::SolveApp::new(solidcraft_engine_app::session(), Default::default());
        assert_eq!(build(&mut app, &script, false).unwrap(), 9);
    }

    #[test]
    fn the_prompt_carries_the_request() {
        assert!(prompt("a gear with 20 teeth").contains("a gear with 20 teeth"));
    }
}
