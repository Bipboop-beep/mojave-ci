// The progress page. Everything it shows comes from data/progress.json (written by
// scripts/progress-page.py from git history) and config.json (links, milestones, people).
"use strict";

const SVGNS = "http://www.w3.org/2000/svg";
const COLORS = {
  fallout: "#ff7a3d", havok: "#3ee0c5", gamebryo: "#ffb547", bethesda: "#ff4f7b",
  core: "#8b6cff", speedtree: "#7ad36b", other: "#7d7163",
};
const DAY = 86400;
const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
const $ = (sel) => document.querySelector(sel);
const fmt = (n) => Math.round(n).toLocaleString("en-US");
const pct = (a, b) => `${Math.round((100 * a) / b)}%`;
const date = (t, opts = { month: "short", day: "numeric" }) =>
  new Date(t * 1000).toLocaleDateString("en-GB", { timeZone: "UTC", ...opts });
const dayTime = (d) => Date.parse(d + "T12:00:00Z") / 1000;
const ease = (x) => 1 - Math.pow(1 - x, 3);
const fullDate = (d) => date(dayTime(d), { day: "numeric", month: "short", year: "numeric" });
const short = (n) => (n >= 1e6 ? `${(n / 1e6).toFixed(2)}M` : fmt(n));

// Source links under a fact: each opens the pull request, commit or file it comes from.
function sources(links) {
  return links && links.length ? el("div", { class: "src" }, links.map((l) => el("a", { href: l.url, target: "_blank", rel: "noopener", text: l.label }))) : null;
}

// One fact as a card: a big number, the headline, the story and its sources.
function storyCard(s, cls = "") {
  return el("article", { class: `story reveal ${cls}` },
    s.stat ? el("div", { class: "s-stat" }, el("b", { text: s.stat }), s.unit ? el("span", { text: s.unit }) : null) : null,
    el("div", { class: "s-when", text: [s.date && fullDate(s.date), s.tag].filter(Boolean).join(" · ") }),
    el("h4", { text: s.title }),
    el("p", { text: s.text }),
    sources(s.links));
}

function el(tag, attrs = {}, ...kids) {
  const svg = ["svg", "g", "path", "line", "rect", "circle", "text", "defs", "linearGradient", "stop", "clipPath", "title"].includes(tag);
  const node = svg ? document.createElementNS(SVGNS, tag) : document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v == null) continue;
    if (k === "text") node.textContent = v;
    else if (k === "html") node.innerHTML = v;
    else node.setAttribute(k, v);
  }
  for (const kid of kids.flat()) if (kid != null) node.append(kid);
  return node;
}

async function load() {
  const [data, config] = await Promise.all([
    fetch("data/progress.json", { cache: "no-cache" }).then((r) => r.json()),
    fetch("config.json", { cache: "no-cache" }).then((r) => r.json()),
  ]);
  return { data, config };
}

function wireLinks(config) {
  for (const a of document.querySelectorAll("[data-link]")) {
    const url = config.links[a.dataset.link];
    if (url) {
      a.href = url;
      a.target = "_blank";
      a.rel = "noopener";
    }
  }
}

// What the page derives from the history: when things started, thresholds crossed, the next landings.
function derive(data, config) {
  const pts = data.points;
  const total = data.translated;
  const firstTranslated = pts.find((p) => p.tr > 0);
  const allTranslated = pts.find((p) => p.tr >= total);
  const firstNative = pts.find((p) => p.n > 0);
  const upcoming = config.upcoming || [];
  let running = data.native;
  const next = upcoming.map((u) => ({ ...u, after: (running += u.adds) }));
  const weekAgo = data.commit_time - 7 * DAY;
  const atWeekAgo = [...pts].reverse().find((p) => p.t <= weekAgo) || pts[0];
  let bestDay = { d: null, n: 0 };
  for (let i = 1; i < data.days.length; i++) {
    const sum = (r) => Object.values(r.n).reduce((a, b) => a + b, 0);
    const gain = sum(data.days[i]) - sum(data.days[i - 1]);
    if (gain > bestDay.n) bestDay = { d: data.days[i].d, n: gain };
  }
  const fork = data.fork && { ...data.fork, gain: data.native - data.fork.native_at_start };
  // Each system's counts on the last day before the fork's first commit.
  const forkStart = fork && new Date(fork.t * 1000).toISOString().slice(0, 10);
  const forkDay = fork && [...data.days].reverse().find((r) => r.d < forkStart);
  return { total, firstTranslated, allTranslated, firstNative, next, weekGain: data.native - atWeekAgo.n, bestDay, fork, forkDay };
}

/* ---------- Hero ---------- */

function hero(data, d) {
  const weeks = Math.round((data.commit_time - d.firstNative.t) / (7 * DAY));
  $("#hero-weeks").textContent = `in ${["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"][weeks] || weeks} weeks`;
  $("#hero-total").textContent = fmt(d.total);
  const last = d.next[d.next.length - 1];
  if (last) $("#hero-next").textContent = `${pct(last.after, d.total)} after the next ${d.next.length} merges →`;
  const chips = [
    d.fork ? [`+${fmt(d.fork.gain)}`, `native on the fork since ${date(d.fork.t, { day: "numeric", month: "short" })}`, "up"] : [`+${fmt(d.weekGain)}`, "native in the last 7 days", "up"],
    ["100%", "of the game translated into Rust"],
    [fmt(data.contributors.length), "people with engine commits"],
  ];
  $("#hero-chips").replaceChildren(
    ...chips.map(([v, l, cls], i) => el("span", { class: `chip ${cls || ""}`, style: `animation-delay:${2.4 + i * 0.15}s` }, el("b", { text: v }), l)),
  );
  $("#hero-pct").textContent = pct(data.native, d.total);
  requestAnimationFrame(() => {
    $("#meter-glow").style.width = (100 * data.native) / d.total + "%";
    $("#meter-fill").style.width = (100 * data.native) / d.total + "%";
    if (last) $("#meter-next").style.width = (100 * last.after) / d.total + "%";
  });
}

/* ---------- The climb chart ---------- */

function climb(data, config, d) {
  const box = $("#climb-chart");
  const tip = $("#climb-tip");
  const pts = data.points;
  const W = box.clientWidth, H = box.clientHeight;
  const m = { l: 52, r: W < 560 ? 18 : 92, t: 16, b: 30 };
  const t0 = pts[0].t - DAY, tNow = data.commit_time;
  const tEnd = tNow + (tNow - t0) * (d.next.length ? 0.1 : 0.01);
  const yMax = Math.ceil(d.total / 10000) * 10000;
  const x = (t) => m.l + ((t - t0) / (tEnd - t0)) * (W - m.l - m.r);
  const y = (v) => H - m.b - (v / yMax) * (H - m.t - m.b);

  const step = (key) => {
    let s = `M${x(t0)},${y(0)}`;
    for (const p of pts) s += `H${x(p.t).toFixed(1)}V${y(p[key]).toFixed(1)}`;
    return s + `H${x(tNow).toFixed(1)}`;
  };
  const area = (key) => step(key) + `V${y(0)}H${x(t0)}Z`;

  const svg = el("svg", { viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": `Native functions over time, reaching ${fmt(data.native)} of ${fmt(d.total)}` });
  svg.append(el("defs", {},
    el("linearGradient", { id: "gN", x1: 0, x2: 1, y1: 0, y2: 0 },
      el("stop", { offset: "0%", "stop-color": "#ff4f7b" }), el("stop", { offset: "60%", "stop-color": "#ff7a3d" }), el("stop", { offset: "100%", "stop-color": "#ffb547" })),
    el("linearGradient", { id: "gNa", x1: 0, x2: 0, y1: 0, y2: 1 },
      el("stop", { offset: "0%", "stop-color": "#ff9a4a", "stop-opacity": 0.45 }), el("stop", { offset: "100%", "stop-color": "#ff4f7b", "stop-opacity": 0.02 })),
    el("linearGradient", { id: "gTa", x1: 0, x2: 0, y1: 0, y2: 1 },
      el("stop", { offset: "0%", "stop-color": "#8b6cff", "stop-opacity": 0.22 }), el("stop", { offset: "100%", "stop-color": "#8b6cff", "stop-opacity": 0 })),
    el("clipPath", { id: "reveal" }, el("rect", { id: "reveal-rect", x: 0, y: 0, width: reduced ? W : 0, height: H })),
  ));

  const axis = el("g", { class: "axis" });
  for (let v = 0; v <= yMax; v += 10000) {
    axis.append(el("line", { x1: m.l, x2: W - m.r, y1: y(v), y2: y(v) }));
    axis.append(el("text", { x: m.l - 8, y: y(v) + 4, "text-anchor": "end", text: v ? `${v / 1000}k` : "0" }));
  }
  const firstMonth = new Date(t0 * 1000);
  axis.append(el("text", { x: m.l + 6, y: H - m.b + 18, text: firstMonth.toLocaleDateString("en-GB", { month: "short", timeZone: "UTC" }) }));
  for (let mo = new Date(Date.UTC(firstMonth.getUTCFullYear(), firstMonth.getUTCMonth() + 1, 1)); mo / 1000 < tEnd; mo.setUTCMonth(mo.getUTCMonth() + 1)) {
    const tx = x(mo / 1000);
    axis.append(el("line", { x1: tx, x2: tx, y1: m.t, y2: H - m.b, "stroke-dasharray": "2 6" }));
    axis.append(el("text", { x: tx + 6, y: H - m.b + 18, text: mo.toLocaleDateString("en-GB", { month: "short", timeZone: "UTC" }) }));
  }
  svg.append(axis);

  const g = el("g", { "clip-path": "url(#reveal)" });
  g.append(el("path", { d: area("tr"), fill: "url(#gTa)" }));
  g.append(el("path", { d: step("tr"), fill: "none", stroke: "#8b6cff", "stroke-width": 2, "stroke-opacity": 0.8 }));
  g.append(el("path", { d: area("n"), fill: "url(#gNa)" }));
  g.append(el("path", { d: step("n"), fill: "none", stroke: "url(#gN)", "stroke-width": 3, "stroke-linejoin": "round" }));
  svg.append(g);

  // Where upstream main stopped, and where the fork took over from it.
  if (d.fork && data.upstream) {
    const fx = x(d.fork.t), uy = y(data.upstream.native);
    const era = el("g", { class: "fade" });
    era.append(el("rect", { x: fx, y: m.t, width: x(tNow) - fx, height: H - m.t - m.b, fill: "rgba(62,224,197,0.06)" }));
    era.append(el("line", { x1: fx, x2: fx, y1: m.t, y2: H - m.b, stroke: "rgba(62,224,197,0.55)", "stroke-dasharray": "4 4" }));
    era.append(el("line", { x1: fx, x2: x(tNow), y1: uy, y2: uy, stroke: "rgba(185,166,255,0.8)", "stroke-width": 1.5, "stroke-dasharray": "6 4" }));
    if (W >= 560) {
      era.append(el("text", { x: fx - 8, y: m.t + 44, "text-anchor": "end", class: "halo", style: "fill:#3ee0c5;font-weight:600", text: "Community fork →" }));
      era.append(el("text", { x: fx + 8, y: uy - 8, "text-anchor": "start", class: "halo", style: "fill:#b9a6ff", text: `upstream main: ${fmt(data.upstream.native)}` }));
    }
    svg.append(era);
  }

  // Annotations: the start of each climb, and the hand-written milestones that fall in the chart.
  const notes = [];
  if (d.firstTranslated) notes.push({ t: d.firstTranslated.t, v: d.firstTranslated.tr, label: "Translation starts" });
  if (d.allTranslated) notes.push({ t: d.allTranslated.t, v: d.allTranslated.tr, label: "Game translated", above: true });
  if (d.firstNative) notes.push({ t: d.firstNative.t, v: d.firstNative.n, label: "First native code" });
  for (const ms of config.milestones || []) {
    if (!ms.chart) continue;
    const t = dayTime(ms.date);
    const at = [...pts].reverse().find((p) => p.t <= t) || pts[0];
    notes.push({ t, v: at.n, label: ms.chart });
  }
  const ann = el("g", { class: "ann fade" });
  if (W >= 560) {
    for (const nt of notes) {
      const nx = x(nt.t), ny = y(nt.v);
      const ly = nt.above ? ny - 26 : Math.min(ny - 40, H - m.b - 60);
      ann.append(el("line", { x1: nx, x2: nx, y1: ny, y2: ly + 6 }));
      ann.append(el("circle", { cx: nx, cy: ny, r: 4 }));
      ann.append(el("text", { x: nx + 6, y: ly, text: nt.label }));
    }
  }
  svg.append(ann);

  // What lands next: a dashed rise from today's count to each landing's total.
  const fut = el("g", { class: "fade" });
  if (d.next.length) {
    let px = x(tNow), py = y(data.native), s = `M${px},${py}`;
    d.next.forEach((u, i) => {
      const nx = x(tNow + ((tEnd - tNow) * (i + 1)) / (d.next.length + 0.4));
      s += `H${nx}V${y(u.after)}`;
    });
    s += `H${x(tEnd)}`;
    fut.append(el("path", { d: s, fill: "none", stroke: "#3ee0c5", "stroke-width": 2, "stroke-dasharray": "5 5" }));
    const last = d.next[d.next.length - 1];
    if (W >= 560) {
      fut.append(el("text", { x: W - m.r + 6, y: y(last.after) + 4, fill: "#3ee0c5", style: "fill:#3ee0c5;font-weight:600", text: fmt(last.after) }));
      fut.append(el("text", { x: W - m.r + 6, y: y(last.after) + 20, text: "next" }));
    }
  }
  svg.append(fut);

  // Today: a pulsing dot on the end of the native line.
  const today = el("g", { class: "fade" });
  today.append(el("circle", { cx: x(tNow), cy: y(data.native), r: 6, fill: "#ffb547", class: reduced ? "" : "pulse" }));
  today.append(el("circle", { cx: x(tNow), cy: y(data.native), r: 5, fill: "#ffb547", stroke: "#0b0910", "stroke-width": 2 }));
  if (W >= 560) today.append(el("text", { x: x(tNow) - 10, y: y(data.native) - 14, "text-anchor": "end", class: "halo", style: "fill:#fff;font-weight:600;font-size:14px", text: `${fmt(data.native)} today` }));
  svg.append(today);

  // Hover: the nearest landing on main.
  const cursor = el("line", { y1: m.t, y2: H - m.b, stroke: "rgba(255,220,180,.35)", "stroke-width": 1, visibility: "hidden" });
  const dot = el("circle", { r: 5, fill: "#ffb547", stroke: "#0b0910", "stroke-width": 2, visibility: "hidden" });
  svg.append(cursor, dot);
  const times = pts.map((p) => p.t);
  const onMove = (ev) => {
    const r = svg.getBoundingClientRect();
    const px = ((ev.clientX - r.left) / r.width) * W;
    const t = t0 + ((px - m.l) / (W - m.l - m.r)) * (tEnd - t0);
    if (t > tNow + DAY / 2 && d.next.length) {
      const last = d.next[d.next.length - 1];
      tip.innerHTML = `<span class="d">Landing next</span><b>${fmt(last.after)}</b>${d.next.map((u) => `+${fmt(u.adds)} ${u.what}${u.who ? ` (${u.who})` : ""}`).join("<br>")}`;
      cursor.setAttribute("visibility", "hidden");
      dot.setAttribute("visibility", "hidden");
    } else {
      let i = times.findIndex((tt) => tt > t);
      i = i === -1 ? pts.length - 1 : Math.max(0, i - 1);
      const p = pts[i];
      const prev = pts[i - 1] || { n: 0, tr: 0 };
      const gain = p.n - prev.n, tgain = p.tr - prev.tr;
      const what = gain > 0 ? `+${fmt(gain)} native` : tgain > 0 ? `+${fmt(tgain)} translated` : "";
      tip.innerHTML = `<span class="d">${date(p.t, { day: "numeric", month: "short", year: "numeric" })}</span>` +
        `<b>${fmt(p.n)} native</b>${fmt(p.tr)} translated${what ? ` · ${what}` : ""}<div class="s">${escapeHtml(p.s)}</div>`;
      const cx = x(Math.max(p.t, t0));
      cursor.setAttribute("x1", cx); cursor.setAttribute("x2", cx); cursor.setAttribute("visibility", "visible");
      dot.setAttribute("cx", cx); dot.setAttribute("cy", y(p.n)); dot.setAttribute("visibility", "visible");
    }
    tip.hidden = false;
    const card = box.parentElement.getBoundingClientRect();
    const left = ev.clientX - card.left;
    tip.style.left = Math.min(Math.max(left - 110, 8), card.width - tip.offsetWidth - 8) + "px";
    tip.style.top = Math.max(ev.clientY - card.top - tip.offsetHeight - 18, 4) + "px";
  };
  const onLeave = () => {
    tip.hidden = true;
    cursor.setAttribute("visibility", "hidden");
    dot.setAttribute("visibility", "hidden");
  };
  svg.addEventListener("pointermove", onMove);
  svg.addEventListener("pointerleave", onLeave);
  box.replaceChildren(svg);

  return { x, t0, tNow, W, svg };
}

// Reveals the chart left to right while the big number counts along with the native line.
function playClimb(data, chart) {
  const rect = $("#reveal-rect");
  const num = $("#hero-native");
  const card = $("#climb-chart");
  const pts = data.points;
  const valueAt = (t) => {
    let v = 0;
    for (const p of pts) { if (p.t > t) break; v = p.n; }
    return v;
  };
  if (reduced) {
    num.textContent = fmt(data.native);
    card.classList.add("drawn");
    return;
  }
  const dur = 3200;
  const start = performance.now();
  const endX = chart.x(chart.tNow);
  const frame = (now) => {
    const k = Math.min(1, (now - start) / dur);
    const e = k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2;
    const px = e * endX;
    rect.setAttribute("width", px + 2);
    const t = chart.t0 + (e * (chart.tNow - chart.t0));
    num.textContent = fmt(k >= 1 ? data.native : valueAt(t));
    if (k < 1) requestAnimationFrame(frame);
    else { rect.setAttribute("width", chart.W); card.classList.add("drawn"); }
  };
  requestAnimationFrame(frame);
}

function escapeHtml(s) {
  return String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
}

/* ---------- By the numbers ---------- */

function stats(data, d) {
  const items = [
    [fmt(d.total), "functions translated into Rust, each checked against the original", ""],
    [fmt(data.native), `native today (${pct(data.native, d.total)})`, "hot"],
    ...(data.upstream ? [[fmt(data.upstream.native), `native on upstream main, unchanged since ${date(data.upstream.last_native_change.t, { day: "numeric", month: "short" })}`, ""]] : []),
    ...(d.fork ? [[`+${fmt(d.fork.gain)}`, `made native on the community fork since ${date(d.fork.t, { day: "numeric", month: "short" })}`, "cool"]] : []),
    [fmt(d.total - data.native), "functions left to make native", ""],
    ...(data.code ? [
      [short(data.code.rust_lines), `lines of Rust in ${fmt(data.code.rust_files)} files${data.upstream_code ? `, up from ${short(data.upstream_code.rust_lines)} on upstream main` : ""}`, ""],
      [fmt(data.code.tests), `automated tests${data.upstream_code ? `, up from ${fmt(data.upstream_code.tests)}` : ""}`, "cool"],
      [fmt(data.code.crates), "crates in the workspace", ""],
    ] : []),
  ];
  $("#climb-stats").replaceChildren(...items.map(([v, l, c]) => el("div", { class: "stat reveal" }, el("div", { class: `v ${c}`, "data-count": v, text: v }), el("div", { class: "l", text: l }))));
}

/* ---------- Milestones ---------- */

function milestones(data, config, d) {
  const pts = data.points;
  const atTime = (t) => ([...pts].reverse().find((p) => p.t <= t) || { n: 0, tr: 0 });
  const items = [];
  const notes = config.milestone_notes || {};
  const noted = (key, it) => ({ ...it, ...(notes[key] || {}) });
  for (const ms of config.milestones || []) items.push({ ...ms, t: dayTime(ms.date) });
  if (d.firstTranslated) items.push(noted("translation_starts", { t: d.firstTranslated.t, title: "Translation begins", text: "The first functions of the game's program are translated into Rust, each marked with its address in the original.", n: `${fmt(d.firstTranslated.tr)} translated` }));
  if (d.allTranslated) items.push(noted("all_translated", { t: d.allTranslated.t, title: "Every function translated", text: `The game now runs on all ${fmt(d.total)} functions translated into Rust.`, n: `${fmt(d.total)} translated` }));
  if (d.firstNative) items.push(noted("first_native", { t: d.firstNative.t, title: "The first native code", text: "The native Rust rewrite starts with the small functions the game calls most often.", n: `${fmt(d.firstNative.n)} native` }));
  const where = (t) => (d.fork && t >= d.fork.t ? "on the community fork" : "on upstream main");
  for (const goal of [10000, 20000, 30000, 35000, 40000, 45000]) {
    const p = pts.find((q) => q.n >= goal);
    if (p) items.push({ t: p.t, title: `${fmt(goal)} native functions`, text: `${pct(p.n, d.total)} of the game is native ${where(p.t)}.`, n: `${fmt(p.n)} native`, commit: p.c });
  }
  const up = data.upstream;
  if (up && up.last_native_change) {
    items.push({ t: up.last_native_change.t, title: "Upstream's last native merge", n: `${fmt(up.native)} native`,
      text: `slaterain merges #1496. Upstream main reaches ${fmt(up.native)} native functions. That count hasn't changed since.`,
      url: `${config.links.upstream}/commit/${up.last_native_change.c}` });
  }
  if (d.fork && config.fork_story) {
    const merges = config.fork_merges || [];
    items.push({ t: d.fork.t, title: config.fork_story.title, n: `from ${fmt(d.fork.native_at_start)}`, fork: true, links: config.fork_story.links,
      text: config.fork_story.text.replace("{upstream}", fmt(d.fork.native_at_start)),
      merges, mergedTotal: merges.reduce((a, m) => a + m.adds, 0) });
  }
  items.push({ t: data.commit_time, title: "Today", text: `${pct(data.native, d.total)} of the game runs as native Rust.`, n: `${fmt(data.native)} native`, today: true });
  items.sort((a, b) => a.t - b.t);
  const list = items.map((it) =>
    el("li", { class: `reveal ${it.today ? "today" : ""} ${it.fork ? "fork" : ""} ${it.tag ? "tagged" : ""}` },
      el("div", { class: "when" }, date(it.t, { day: "numeric", month: "short", year: "numeric" }), it.tag ? el("span", { class: "ms-tag", text: it.tag }) : null),
      el("div", { class: "what" }, it.url ? el("a", { href: it.url, target: "_blank", rel: "noopener", text: it.title }) : it.title, it.n ? el("span", { class: "n", text: it.n }) : null),
      el("p", { text: it.text }),
      it.merges ? null : sources(it.links),
      it.merges ? el("ul", { class: "merges" }, it.merges.map((m) => el("li", {},
        el("b", { text: `+${fmt(m.adds)}` }), " ", el("span", { class: "who", text: m.who }), " ",
        m.url ? el("a", { href: m.url, target: "_blank", rel: "noopener", text: m.what }) : m.what))) : null,
      it.merges ? el("p", { class: "small-note", text: config.fork_story.after.replace("{merged}", fmt(it.mergedTotal)) }) : null,
      it.merges ? sources(it.links) : null));
  for (const u of d.next) {
    list.push(el("li", { class: "reveal next" },
      el("div", { class: "when", text: u.status || "Next" }),
      el("div", { class: "what" }, u.url ? el("a", { href: u.url, target: "_blank", rel: "noopener", text: u.what }) : u.what, el("span", { class: "n", text: `+${fmt(u.adds)} → ${fmt(u.after)}` })),
      el("p", { text: `${u.who ? `By ${u.who}. ` : ""}The game will be ${pct(u.after, d.total)} native.` })));
  }
  $("#timeline").replaceChildren(...list);
}

/* ---------- Get involved ---------- */

function picks(data, config) {
  const base = config.links.batches;
  $("#picks").replaceChildren(...(data.start_here || []).map((p) =>
    el("a", { class: "pick", href: `${base}#start-here`, target: "_blank", rel: "noopener" },
      el("code", { text: p.id }), el("span", { text: p.what.replace(/\s+/g, " ") }))));
}

/* ---------- Dig deeper ---------- */

function systemTotals(data, config, d) {
  const out = [];
  for (const [key, s] of Object.entries(config.systems)) {
    const crates = s.crates.map((c) => ({ name: c, ...(data.crates[c] || { translated: 0, native: 0 }) }));
    const translated = crates.reduce((a, c) => a + c.translated, 0);
    const native = crates.reduce((a, c) => a + c.native, 0);
    const next = d.next.filter((u) => u.system === key).reduce((a, u) => a + u.adds, 0);
    const atFork = d.forkDay ? d.forkDay.n[key] || 0 : null;
    out.push({ key, ...s, crates, translated, native, next, atFork, forkGain: atFork === null ? 0 : native - atFork });
  }
  return out;
}

function stackChart(data, config) {
  const box = $("#stack-chart");
  const W = box.clientWidth, H = box.clientHeight;
  const m = { l: 52, r: 16, t: 12, b: 28 };
  const days = data.days.filter((r) => Object.values(r.n).some((v) => v > 0));
  const start = dayTime(days[0].d) - DAY, end = dayTime(days[days.length - 1].d);
  const keys = Object.keys(config.systems);
  const yMax = Math.ceil(data.native / 5000) * 5000;
  const x = (t) => m.l + ((t - start) / (end - start)) * (W - m.l - m.r);
  const y = (v) => H - m.b - (v / yMax) * (H - m.t - m.b);
  const svg = el("svg", { viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": "Native functions per system over time" });
  const axis = el("g", { class: "axis" });
  for (let v = 0; v <= yMax; v += yMax / 4) {
    axis.append(el("line", { x1: m.l, x2: W - m.r, y1: y(v), y2: y(v) }));
    axis.append(el("text", { x: m.l - 8, y: y(v) + 4, "text-anchor": "end", text: v ? `${v / 1000}k` : "0" }));
  }
  const ticks = Math.max(2, Math.floor((W - m.l - m.r) / 110));
  for (let i = 0; i <= ticks; i++) {
    const t = start + ((end - start) * i) / ticks;
    axis.append(el("text", { x: x(t), y: H - 8, "text-anchor": "middle", text: date(t) }));
  }
  svg.append(axis);
  const base = days.map(() => 0);
  const series = [];
  for (const k of keys) {
    const top = days.map((r, i) => base[i] + (r.n[k] || 0));
    let s = `M${x(dayTime(days[0].d))},${y(base[0])}`;
    days.forEach((r, i) => (s += `L${x(dayTime(r.d)).toFixed(1)},${y(top[i]).toFixed(1)}`));
    for (let i = days.length - 1; i >= 0; i--) s += `L${x(dayTime(days[i].d)).toFixed(1)},${y(base[i]).toFixed(1)}`;
    series.push(el("path", { d: s + "Z", fill: COLORS[k], "fill-opacity": 0.75, stroke: COLORS[k], "stroke-width": 1 }, el("title", { text: config.systems[k].name })));
    top.forEach((v, i) => (base[i] = v));
  }
  const clip = el("clipPath", { id: "stack-reveal" }, el("rect", { id: "stack-rect", x: 0, y: 0, width: reduced ? W : 0, height: H }));
  svg.append(el("defs", {}, clip), el("g", { "clip-path": "url(#stack-reveal)" }, series));
  box.replaceChildren(svg);
  $("#stack-legend").replaceChildren(...keys.map((k) => el("span", { class: "lg", style: `--c:${COLORS[k]}`, text: config.systems[k].name })));
  once(box, () => {
    if (reduced) return;
    const r = $("#stack-rect"), t0 = performance.now();
    const f = (now) => { const k = Math.min(1, (now - t0) / 1600); r.setAttribute("width", ease(k) * W); if (k < 1) requestAnimationFrame(f); };
    requestAnimationFrame(f);
  });
}

function systems(data, config, d) {
  const list = systemTotals(data, config, d).sort((a, b) => b.translated - a.translated);
  const crates = Object.values(data.crates), past = crates.filter((c) => c.native >= 0.85 * c.translated).length;
  $("#systems-note").textContent = `${past} of ${crates.length} engine crates are over 85% native. Follow each system's progress over time or tap it to see its crates.`;
  $("#systems").replaceChildren(...list.map((s) => {
    const color = COLORS[s.key];
    const card = el("div", { class: "sys", tabindex: 0, role: "button", "aria-expanded": "false" },
      el("div", { class: "sys-top" },
        el("h3", {}, el("span", { class: "dot", style: `background:${color}` }), s.name),
        el("span", { class: "pct", style: `color:${color}`, text: pct(s.native, s.translated) })),
      el("div", { class: "blurb", text: s.blurb }),
      s.story ? el("p", { class: "sys-story", text: s.story }) : null,
      el("div", { class: "bar" },
        s.next ? el("i", { class: "nx grow", style: `background:${color}`, "data-w": (100 * (s.native + s.next)) / s.translated }) : null,
        el("i", { class: "grow", style: `background:${color}`, "data-w": (100 * s.native) / s.translated })),
      el("div", { class: "nums" },
        el("span", { text: `${fmt(s.native)} of ${fmt(s.translated)} native` }),
        el("span", { text: s.next ? `+${fmt(s.next)} next` : s.native === s.translated ? "done ✓" : `${fmt(s.translated - s.native)} left` })),
      s.forkGain > 0 ? el("div", { class: "fork-gain" }, el("b", { text: `+${fmt(s.forkGain)}` }), ` on the community fork, from ${fmt(s.atFork)}`) : null,
      sources(s.links),
      el("div", { class: "crates" }, s.crates.sort((a, b) => b.translated - a.translated).map((c) =>
        el("div", { class: "crate" },
          el("code", { text: c.name }),
          el("div", { class: "bar" }, el("i", { style: `background:${color};width:${(100 * c.native) / c.translated}%` })),
          el("span", { text: pct(c.native, c.translated) })))));
    const toggle = () => { card.classList.toggle("open"); card.setAttribute("aria-expanded", card.classList.contains("open")); };
    card.addEventListener("click", (e) => { if (!e.target.closest("a")) toggle(); });
    card.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); toggle(); } });
    return card;
  }));
  growBars($("#systems"));
}

function growBars(root) {
  once(root, () => root.querySelectorAll(".grow").forEach((b) => (b.style.width = b.dataset.w + "%")));
}

function creator(data, config, d, badges) {
  const c = config.creator;
  if (!c) return;
  const me = data.contributors.find((p) => p.name === c.name) || { native: 0, translated: 0, commits: 0 };
  const days = Math.round((d.allTranslated.t - d.firstTranslated.t) / DAY);
  $("#creator-img").src = `https://github.com/${c.github}.png?size=264`;
  $("#creator-lead").textContent = c.lead;
  $("#creator-name").textContent = c.name;
  $("#creator-aka").textContent = `Also known as ${c.aka.join(" and ")}`;
  $("#creator-text").textContent = c.text.replace("{total}", fmt(d.total)).replace("{days}", days);
  const items = [
    [fmt(d.total), "functions translated"],
    [fmt(data.upstream ? data.upstream.native : me.native), "native on upstream main"],
    [fmt(me.commits), "engine commits"],
    ...(c.records || []).map((r) => [r.v, r.l, r.url]),
  ];
  $("#creator-stats").replaceChildren(...items.map(([v, l, url]) => url
    ? el("a", { class: "chip", href: url, target: "_blank", rel: "noopener" }, el("b", { text: v }), l)
    : el("span", { class: "chip" }, el("b", { text: v }), l)),
    el("div", { class: "badges" }, (badges.people[c.name] || []).map(badgeEl)));
}

// slaterain's history: commits per day from the first commit to today, and the chapters in config.json.
function road(data, config, d) {
  const c = config.creator, days = data.creator_days || {};
  if (!c || !c.history) return;
  const keys = Object.keys(days);
  const first = dayTime(keys[0]), last = dayTime(keys[keys.length - 1]);
  const total = Object.values(days).reduce((a, b) => a + b, 0);
  const span = Math.round((last - first) / DAY) + 1;
  $("#road-sub").textContent = `${fmt(total)} commits to the engine and ${fmt(c.prs)} merged pull requests in ${span} days, from ${date(first, { day: "numeric", month: "long" })} to ${date(last, { day: "numeric", month: "long" })}. Each bar is one day of slaterain's work.`;

  const box = $("#road-chart"), tip = $("#road-tip");
  const W = box.clientWidth, H = box.clientHeight, m = { l: 36, r: 8, t: 10, b: 24 };
  const end = data.commit_time;
  const n = Math.round((end - first) / DAY) + 1;
  const max = Math.max(...Object.values(days));
  const bw = (W - m.l - m.r) / n;
  const y = (v) => H - m.b - (v / max) * (H - m.t - m.b);
  const svg = el("svg", { viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": "slaterain's commits per day" });
  const axis = el("g", { class: "axis" });
  for (const v of [0, Math.round(max / 2), max]) {
    axis.append(el("line", { x1: m.l, x2: W - m.r, y1: y(v), y2: y(v) }));
    axis.append(el("text", { x: m.l - 6, y: y(v) + 4, "text-anchor": "end", text: String(v) }));
  }
  svg.append(axis);
  const bars = el("g", { class: "road-bars" });
  for (let i = 0; i < n; i++) {
    const t = first + i * DAY, key = new Date(t * 1000).toISOString().slice(0, 10), v = days[key] || 0;
    const bx = m.l + i * bw;
    if (v) {
      const r = el("rect", { x: bx + bw * 0.12, width: Math.max(1, bw * 0.76), y: y(v), height: H - m.b - y(v), rx: Math.min(2, bw / 3),
        fill: "url(#gRoad)", style: reduced ? "" : `transform-origin:0 ${H - m.b}px;transform:scaleY(0);transition:transform .9s cubic-bezier(.2,.7,.2,1) ${i * 12}ms` });
      r.dataset.tip = `<span class="d">${date(t, { day: "numeric", month: "short" })}</span><b>${v} commit${v === 1 ? "" : "s"}</b>`;
      bars.append(r);
    }
  }
  const hx = m.l + ((last - first) / DAY + 1) * bw;
  svg.append(el("defs", {}, el("linearGradient", { id: "gRoad", x1: 0, x2: 0, y1: 0, y2: 1 },
    el("stop", { offset: "0%", "stop-color": "#ffb547" }), el("stop", { offset: "100%", "stop-color": "#ff4f7b" }))), bars);
  if (end - last > 2 * DAY) {
    svg.append(el("rect", { x: hx, y: m.t, width: W - m.r - hx, height: H - m.t - m.b, fill: "rgba(139,108,255,0.08)" }));
    svg.append(el("text", { x: (hx + W - m.r) / 2, y: m.t + 16, "text-anchor": "middle", style: "fill:#b9a6ff", text: "hiatus" }));
  }
  for (const [label, t] of [["Oct", dayTime("2026-10-01")], ["Nov", dayTime("2026-11-01")], ["Dec", dayTime("2026-12-01")]]) {
    if (t < first || t > end) continue;
    axis.append(el("text", { x: m.l + ((t - first) / DAY) * bw, y: H - 6, text: label }));
  }
  svg.addEventListener("pointermove", (ev) => {
    const r = ev.target.dataset && ev.target.dataset.tip;
    if (!r) { tip.hidden = true; return; }
    tip.innerHTML = r; tip.hidden = false;
    const card = box.parentElement.getBoundingClientRect();
    tip.style.left = Math.min(ev.clientX - card.left + 10, card.width - 150) + "px";
    tip.style.top = Math.max(ev.clientY - card.top - 60, 4) + "px";
  });
  svg.addEventListener("pointerleave", () => (tip.hidden = true));
  box.replaceChildren(svg);
  once(box, () => bars.querySelectorAll("rect").forEach((r) => (r.style.transform = "scaleY(1)")));

  $("#road-list").replaceChildren(...c.history.map((h, i) =>
    el("li", { class: `reveal ${i === c.history.length - 1 ? "end" : ""}` },
      el("div", { class: "when", text: date(dayTime(h.date), { day: "numeric", month: "short", year: "numeric" }) }),
      el("div", { class: "what" }, h.url ? el("a", { href: h.url, target: "_blank", rel: "noopener", text: h.title }) : h.title),
      h.stat ? el("div", { class: "r-stat" }, el("b", { text: h.stat }), h.unit || "") : null,
      el("p", { text: h.text }),
      sources(h.links))));
}

function builtOn(config) {
  $("#built-on").replaceChildren(...(config.built_on || []).map((b) =>
    el("a", { href: b.url, target: "_blank", rel: "noopener" }, b.name, el("span", { text: b.who }))));
}

function people(data, config, badges) {
  if (config.crew_note) $("#crew-note").textContent = config.crew_note;
  const info = config.people || {};
  const featured = config.featured || [];
  const creatorName = config.creator && config.creator.name;
  const sorted = data.contributors.filter((p) => p.name !== creatorName).sort((a, b) => {
    const fa = featured.indexOf(a.name), fb = featured.indexOf(b.name);
    if (fa !== fb) return (fa === -1 ? 99 : fa) - (fb === -1 ? 99 : fb);
    return b.native - a.native || b.translated - a.translated || b.commits - a.commits;
  });
  $("#people").replaceChildren(...sorted.map((p) => {
    const meta = info[p.name] || {};
    const gh = meta.github;
    const avatar = el("div", { class: "avatar" }, gh ? el("img", { src: `https://github.com/${gh}.png?size=96`, alt: "", loading: "lazy" }) : p.name.slice(0, 1).toUpperCase());
    const translatedAll = p.translated >= data.translated * 0.95;
    const tags = [
      p.native ? el("span", { class: "tag n", text: `${fmt(p.native)} native` }) : null,
      translatedAll ? el("span", { class: "tag t", text: "translated the game" }) : p.translated ? el("span", { class: "tag t", text: `${fmt(p.translated)} translated` }) : null,
      el("span", { class: "tag", text: `${fmt(p.commits)} commit${p.commits === 1 ? "" : "s"}` }),
    ];
    const name = gh ? el("a", { class: "name", href: `https://github.com/${gh}`, target: "_blank", rel: "noopener", text: p.name }) : el("div", { class: "name", text: p.name });
    return el("div", { class: `person reveal ${featured.includes(p.name) ? "featured" : ""}` }, avatar,
      el("div", {}, name, p.names && p.names.length ? el("div", { class: "aka", text: `also ${p.names.join(", ")}` }) : null,
        meta.role ? el("div", { class: "role", text: meta.role }) : null, el("div", { class: "tags" }, tags),
        (badges.people[p.name] || []).length ? el("div", { class: "badges" }, badges.people[p.name].map(badgeEl)) : null));
  }));
}

function left(data, config, d) {
  const crateSystem = {};
  for (const [k, s] of Object.entries(config.systems)) for (const c of s.crates) crateSystem[c] = k;
  const crates = Object.entries(data.crates).map(([name, c]) => ({ name, ...c, left: c.translated - c.native, folders: data.left[name] || {} }))
    .sort((a, b) => b.left - a.left);
  const remaining = d.total - data.native;
  const batchesLeft = crates.reduce((a, c) => a + ((c.batches || 0) - (c.done || 0)), 0);
  $("#left-note").textContent = `${fmt(remaining)} functions still need a native version. The batch list groups them into ${fmt(batchesLeft)} batches you can claim.`;
  $("#bosses").replaceChildren(...(config.boss_fights || []).map((b) =>
    el("div", { class: "boss" },
      el("div", { class: "b-check", text: "✓" }),
      el("div", {}, el("div", { class: "b-name" }, el("code", { text: b.name }), b.lines ? el("span", { text: `${fmt(b.lines)} lines` }) : null),
        el("div", { class: "b-what", text: b.text }), sources(b.links)))));
  $("#left").replaceChildren(...crates.map((c) => {
    const color = COLORS[crateSystem[c.name]] || COLORS.other;
    const folders = Object.entries(c.folders).slice(0, 6);
    const maxF = Math.max(1, ...folders.map(([, n]) => n));
    return el("div", { class: `left-card ${c.left ? "" : "done"}` },
      el("h3", {}, el("code", { text: c.name }), el("span", { text: c.left ? fmt(c.left) : "done ✓" })),
      el("div", { class: "meta", text: `${pct(c.native, c.translated)} native${c.batches ? ` · ${c.batches - c.done} of ${c.batches} batches open` : ""}` }),
      folders.map(([f, n]) => el("div", { class: "folder" },
        el("code", { text: f }),
        el("div", { class: "bar" }, el("i", { style: `background:${color};width:${(100 * n) / maxF}%` })),
        el("span", { text: fmt(n) }))));
  }));
}

function landings(data, config, d) {
  const pts = data.points;
  const top = pts.reduce((best, p, i) => { const g = p.n - (i ? pts[i - 1].n : 0); return g > best.g ? { ...p, g } : best; }, { g: 0 });
  const records = [
    ...(top.g ? [{ stat: `+${fmt(top.g)}`, unit: "native", title: "Most functions in one change on main", text: top.s, date: new Date(top.t * 1000).toISOString().slice(0, 10), links: [{ label: top.c.slice(0, 7), url: `${config.links.repo}/commit/${top.c}` }] }] : []),
    ...(d.bestDay.n ? [{ stat: `+${fmt(d.bestDay.n)}`, unit: "native", title: "Biggest day", text: "The most functions made native on main in one day.", date: d.bestDay.d }] : []),
    ...(config.records || []),
  ];
  $("#records").replaceChildren(...records.map((r) => storyCard(r, "record")));
  const gains = pts.map((p, i) => ({ ...p, gain: p.n - (i ? pts[i - 1].n : 0) })).filter((p) => p.gain > 0)
    .sort((a, b) => b.gain - a.gain).slice(0, 15);
  $("#landings").replaceChildren(...gains.map((p) =>
    el("li", {},
      el("span", { class: "plus", text: `+${fmt(p.gain)}` }),
      el("span", { class: "date", text: date(p.t, { day: "numeric", month: "short" }) }),
      el("span", { class: "subj" }, p.s, el("a", { href: `${config.links.repo}/commit/${p.c}`, target: "_blank", rel: "noopener", text: p.c.slice(0, 7) })))));
}

function bugHunts(config) {
  $("#hunts").replaceChildren(...(config.bug_hunts || []).map((s) => storyCard(s, "hunt")));
}

// One download button per system, like a software download page: each links to that system's
// file in the fork's latest playtest release, and the visitor's own system comes first. The line
// under them names the exact build: its release, commit, date and native count.
const SYSTEMS = [
  { key: "windows", name: "Windows", needs: "Windows 10 or 11, 64-bit" },
  { key: "linux", name: "Linux", needs: "x86-64, glibc 2.34+, Vulkan" },
  { key: "macos", name: "macOS", needs: "Apple silicon, macOS 11+" },
];

function visitorSystem() {
  const p = `${(navigator.userAgentData && navigator.userAgentData.platform) || ""} ${navigator.platform || ""} ${navigator.userAgent}`;
  if (/android|iphone|ipad/i.test(p)) return null;
  if (/win/i.test(p)) return "windows";
  if (/mac/i.test(p)) return "macos";
  if (/linux|x11/i.test(p)) return "linux";
  return null;
}

function downloads(data, config) {
  const r = data.release;
  if (!r) return;
  const mine = visitorSystem();
  const mb = (b) => `${Math.round(b / 1e6)} MB`;
  const buttons = [...SYSTEMS].sort((a, b) => (b.key === mine) - (a.key === mine)).map((sys) => {
    const asset = r.assets.find((a) => new RegExp(sys.key, "i").test(a.name));
    if (!asset) return el("span", { class: "dl soon" }, el("b", { text: sys.name }), el("small", { text: "coming soon" }));
    return el("a", { class: `dl ${sys.key === mine ? "mine" : ""}`, href: asset.url, title: asset.name },
      el("b", { text: `Download for ${sys.name}` }), el("small", { text: `${sys.needs} · ${mb(asset.bytes)}` }));
  });
  $("#downloads").hidden = false;
  $("#downloads").replaceChildren(...buttons);
  $("#build-info").hidden = false;
  $("#build-info").replaceChildren(
    el("a", { href: r.url, target: "_blank", rel: "noopener" }, el("b", { text: r.name })), el("br"),
    "Built from ", el("a", { href: `${config.links.repo}/commit/${r.commit}`, target: "_blank", rel: "noopener", text: r.commit.slice(0, 7) }),
    ` on fork main, ${date(Date.parse(r.published) / 1000, { day: "numeric", month: "short", year: "numeric" })} · `,
    el("b", { text: `${fmt(r.native)} of ${fmt(r.translated)} native (${pct(r.native, r.translated)})` }));
}

function playtestFinds(config) {
  $("#finds").replaceChildren(...(config.playtest_finds || []).map((s) => storyCard(s, "find")));
}

function tabs() {
  const buttons = document.querySelectorAll(".tabs button");
  for (const b of buttons) {
    b.addEventListener("click", () => {
      for (const o of buttons) o.setAttribute("aria-selected", String(o === b));
      for (const p of document.querySelectorAll(".panel")) p.hidden = p.dataset.panel !== b.dataset.tab;
      if (b.dataset.tab === "agents" && window.__data) weeklyChart(window.__data.agents);
    });
  }
}


/* ---------- Agents and models ---------- */

const MAKER_COLORS = { Anthropic: "#ff8a4a", OpenAI: "#3ee0c5", Google: "#5aa9ff", "Zhipu AI": "#8b6cff", Unknown: "#7d7163" };
const HARNESS_COLORS = { "Claude Code": "#ff8a4a", Amp: "#ffd166", "T3 Code": "#b9a6ff", "No agent named": "#4a4152" };
const EFFORTS = ["low", "medium", "high"];

function makerOf(name, config) {
  for (const m of Object.values(config.models || {})) if (m.name === name) return m.maker;
  return name.startsWith("Claude") ? "Anthropic" : "Unknown";
}

const named = (name) => !/not (named|recorded)/.test(name);

function agentsPanel(data, config, badges) {
  const a = data.agents;
  if (!a) return;
  const span = (r) => r.first ? `${date(r.first, { day: "numeric", month: "short" })} to ${date(r.last, { day: "numeric", month: "short" })}` : "";
  $("#agents-note").textContent = "We use AI coding agents to build almost all of nv-rs. People choose the work, review it and decide what to merge. " +
    `These counts come from engine commits. Every number is a floor. Upstream squash merges drop AI co-author lines, and ${fmt(a.untraced.commits)} engine commits name no agent.`;

  const realModels = Object.keys(a.models).filter(named);
  $("#agent-totals").replaceChildren(...[
    [fmt(a.traced.commits), "engine commits that name an agent"],
    [String(realModels.length), "models named"],
    [String(Object.keys(a.harnesses).filter((h) => h !== "T3 Code").length + 1), "harnesses, Codex included"],
    [fmt(a.threads_recorded), "Amp threads with model and effort"],
  ].map(([v, l]) => el("div", { class: "stat" }, el("div", { class: "v", text: v }), el("div", { class: "l", text: l }))));

  const notes = config.harness_notes || {};
  const harnessCards = Object.entries(a.harnesses).map(([name, h]) => {
    const top = Object.entries(h.models).filter(([m]) => named(m)).slice(0, 4);
    const extra = [h.sessions ? `${h.sessions} linked sessions` : null, h.threads ? `${h.threads} threads` : null].filter(Boolean).join(" · ");
    return el("div", { class: "harness", style: `--c:${HARNESS_COLORS[name] || "#7d7163"}` },
      el("div", { class: "h-top" }, el("h4", { text: name }), el("span", { class: "h-n", text: fmt(h.commits) })),
      el("div", { class: "h-sub", text: `engine commits · ${span(h)}${extra ? " · " + extra : ""}` }),
      el("p", { text: notes[name] || "" }),
      el("div", { class: "chips-row" }, top.map(([m, n]) => el("span", { class: "tag", text: `${m} ${fmt(n)}` }))));
  });
  if (notes.Codex) harnessCards.push(el("div", { class: "harness muted", style: "--c:#7d7163" },
    el("div", { class: "h-top" }, el("h4", { text: "Codex" }), el("span", { class: "h-n", text: "N/A" })),
    el("div", { class: "h-sub", text: "no commit names it" }), el("p", { text: notes.Codex })));
  $("#harnesses").replaceChildren(...harnessCards);
  $("#labs").replaceChildren(...(config.labs || []).map((l) =>
    el("div", { class: "lab", style: `--c:${MAKER_COLORS[l.maker] || "#7d7163"}` },
      el("h4", { text: l.maker }), el("div", { class: "chips-row" }, l.models.map((m) => el("span", { class: "tag", text: m }))),
      el("p", { text: l.text }), sources(l.links))));
  $("#tools").replaceChildren(...(config.tools || []).map((t) =>
    el(t.url ? "a" : "div", { class: "tool", ...(t.url ? { href: t.url, target: "_blank", rel: "noopener" } : {}) }, el("b", { text: t.name }), el("span", { text: t.what }))));

  const maxCommits = Math.max(...Object.values(a.models).map((m) => m.commits));
  $("#models").replaceChildren(...Object.entries(a.models).map(([name, m]) => {
    const maker = makerOf(name, config);
    const color = MAKER_COLORS[maker] || MAKER_COLORS.Unknown;
    const efforts = Object.entries(m.effort).map(([e, n]) => el("span", { class: `tag effort-${e.replace(/ /g, "-")}`, text: `${e} ${fmt(n)}` }));
    return el("div", { class: `model ${named(name) ? "" : "muted"}` },
      el("div", { class: "m-head" },
        el("div", {}, el("h4", {}, el("span", { class: "dot", style: `background:${color}` }), name), el("div", { class: "m-maker", text: `${maker} · ${Object.keys(m.harness).join(", ")}` })),
        el("div", { class: "m-nums" }, el("b", { text: fmt(m.commits) }), " commits", el("br"), el("b", { text: fmt(m.native) }), " native")),
      el("div", { class: "bar" }, el("i", { class: "grow", style: `background:${color}`, "data-w": (100 * m.commits) / maxCommits })),
      el("div", { class: "chips-row" }, el("span", { class: "chips-label", text: "Reasoning" }), efforts),
      (badges.agents[name] || []).length ? el("div", { class: "badges" }, badges.agents[name].map(badgeEl)) : null);
  }));
  growBars($("#models"));

  $("#effort-note").textContent = "Amp records reasoning effort per thread. Claude Code commits omit it, so they count as not recorded. The rows show Amp threads that committed.";
  const maxThreads = Math.max(...EFFORTS.map((e) => (a.efforts[e] || {}).threads || 0));
  $("#efforts").replaceChildren(...EFFORTS.filter((e) => a.efforts[e]).map((e) => {
    const r = a.efforts[e];
    return el("div", { class: `effort-row effort-${e}` },
      el("div", { class: "e-name", text: e }),
      el("div", { class: "bar" }, el("i", { class: "grow", "data-w": (100 * r.threads) / maxThreads })),
      el("div", { class: "e-nums", text: `${r.threads} threads · ${fmt(r.commits)} commits` }),
      el("div", { class: "chips-row" }, Object.entries(r.models).map(([m, n]) => el("span", { class: "tag", text: `${m} ${fmt(n)}` }))));
  }));
  growBars($("#efforts"));

  const stages = [["lead", "Lead", "Plans the train and hands out batches"], ["batch", "Batch workers", "Make one batch native each"],
    ["repair", "Repair workers", "Fix what review and the checks found"], ["train", "Train prep", "Combines the ready batches for main"]];
  $("#pipeline").replaceChildren(...stages.flatMap(([role, title, what], i) => {
    const rows = Object.entries(a.models).map(([m, r]) => [m, (r.roles || {})[role] || 0]).filter(([, n]) => n);
    const card = el("div", { class: "stage" }, el("div", { class: "s-title", text: title }), el("div", { class: "s-what", text: what }),
      rows.map(([m, n]) => el("div", { class: "s-row" }, el("span", { class: "dot", style: `background:${MAKER_COLORS[makerOf(m, config)]}` }),
        el("span", { text: m }), el("b", { text: `${n}×` }))));
    return i ? [el("div", { class: "arrow", text: "→" }), card] : [card];
  }));

  weeklyChart(a);
}

function weeklyChart(a) {
  const box = $("#weekly-chart"), tip = $("#weekly-tip");
  const keys = ["Claude Code", "Amp", "No agent named"];
  $("#weekly-legend").replaceChildren(...keys.map((k) => el("span", { class: "lg", style: `--c:${HARNESS_COLORS[k]}`, text: k })));
  $("#weekly-legend").classList.add("sys-legend");
  const W = box.clientWidth || 800, H = box.clientHeight || 260, m = { l: 40, r: 8, t: 10, b: 26 };
  const rows = a.weekly;
  const max = Math.max(...rows.map((r) => keys.reduce((s, k) => s + (r[k] || 0), 0)));
  const bw = (W - m.l - m.r) / rows.length;
  const y = (v) => H - m.b - (v / max) * (H - m.t - m.b);
  const svg = el("svg", { viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": "Engine commits per week by harness" });
  const axis = el("g", { class: "axis" });
  for (const v of [0, Math.round(max / 2), max]) {
    axis.append(el("line", { x1: m.l, x2: W - m.r, y1: y(v), y2: y(v) }));
    axis.append(el("text", { x: m.l - 6, y: y(v) + 4, "text-anchor": "end", text: String(v) }));
  }
  rows.forEach((r, i) => { if (i % 2 === 0) axis.append(el("text", { x: m.l + i * bw + bw / 2, y: H - 8, "text-anchor": "middle", text: date(dayTime(r.w), { day: "numeric", month: "short" }) })); });
  svg.append(axis);
  rows.forEach((r, i) => {
    let base = 0;
    const g = el("g", {});
    for (const k of keys) {
      const v = r[k] || 0;
      if (!v) continue;
      g.append(el("rect", { x: m.l + i * bw + bw * 0.15, width: bw * 0.7, y: y(base + v), height: y(base) - y(base + v), fill: HARNESS_COLORS[k], rx: 2 }));
      base += v;
    }
    g.dataset.tip = `<span class="d">Week of ${date(dayTime(r.w), { day: "numeric", month: "short" })}</span>` + keys.map((k) => `${k}: <b style="display:inline;font-size:14px">${r[k] || 0}</b>`).join("<br>");
    svg.append(g);
  });
  svg.addEventListener("pointermove", (ev) => {
    const g = ev.target.closest("g");
    if (!g || !g.dataset.tip) { tip.hidden = true; return; }
    tip.innerHTML = g.dataset.tip; tip.hidden = false;
    const card = box.parentElement.getBoundingClientRect();
    tip.style.left = Math.min(ev.clientX - card.left + 10, card.width - 220) + "px";
    tip.style.top = Math.max(ev.clientY - card.top - 110, 4) + "px";
  });
  svg.addEventListener("pointerleave", () => (tip.hidden = true));
  box.replaceChildren(svg);
}

/* ---------- Achievements ---------- */

// Each badge: who can hold it (person or agent), its rule over the refreshed data, and how it is earned.
// Badges in one group are tiers: a holder shows only the highest.
const BADGES = [
  { id: "founder", for: "person", icon: "🏛️", name: "Founder", tier: "legend", how: "Started nv-rs and leads it.", test: (p, c) => p.name === c.creator },
  { id: "rosetta", for: "person", icon: "📜", name: "Rosetta Stone", tier: "legend", how: "Translated 10,000+ of the game's functions into Rust.", test: (p) => p.translated >= 10000 },
  { id: "n10k", group: "native", for: "person", icon: "⚡", name: "Native 10k", tier: "gold", how: "10,000+ functions made native in commits they wrote or co-wrote.", test: (p) => p.native >= 10000 },
  { id: "n5k", group: "native", for: "person", icon: "⚡", name: "Native 5k", tier: "silver", how: "5,000+ functions made native.", test: (p) => p.native >= 5000 },
  { id: "n1k", group: "native", for: "person", icon: "⚡", name: "Native 1k", tier: "bronze", how: "1,000+ functions made native.", test: (p) => p.native >= 1000 },
  { id: "n1", group: "native", for: "person", icon: "✨", name: "First native", tier: "base", how: "Made a first function native.", test: (p) => p.native >= 1 },
  { id: "bigbang", for: "person", icon: "💥", name: "Big Bang", tier: "gold", how: "1,000+ functions made native in a single commit.", test: (p) => p.biggest >= 1000 },
  { id: "havok", for: "person", icon: "🪐", name: "Physics wrangler", tier: "silver", how: "500+ Havok functions made native.", test: (p) => (p.systems.havok || 0) >= 500 },
  { id: "gamebryo", for: "person", icon: "🎞️", name: "Scene builder", tier: "silver", how: "500+ Gamebryo functions made native.", test: (p) => (p.systems.gamebryo || 0) >= 500 },
  { id: "fallout", for: "person", icon: "☢️", name: "Wasteland logic", tier: "silver", how: "5,000+ Fallout game-logic functions made native.", test: (p) => (p.systems.fallout || 0) >= 5000 },
  { id: "bethesda", for: "person", icon: "🧱", name: "Bethesda tinkerer", tier: "bronze", how: "100+ Bethesda engine functions made native.", test: (p) => (p.systems.bethesda || 0) >= 100 },
  { id: "bug", for: "person", icon: "🐞", name: "Exterminator", tier: "bronze", how: "Landed a crash, hang or freeze fix.", test: (p) => p.crash_fixes >= 1 },
  { id: "streak", for: "person", icon: "🔥", name: "On a roll", tier: "silver", how: "Committed seven days in a row.", test: (p) => p.streak >= 7 },
  { id: "owl", for: "person", icon: "🦉", name: "Night owl", tier: "bronze", how: "Made 10+ commits between midnight and 5 am local time.", test: (p) => p.night >= 10 },
  { id: "pioneer", for: "person", icon: "🚩", name: "Fork pioneer", tier: "bronze", how: "Has engine commits on the community fork.", test: (p) => p.fork >= 1 },
  { id: "dayone", for: "person", icon: "🌅", name: "Week one", tier: "silver", how: "Committed in the project's first week.", test: (p, c) => p.first <= c.start + 7 * DAY },
  { id: "c1000", group: "commits", for: "person", icon: "🏆", name: "Thousand commits", tier: "gold", how: "1,000+ engine commits.", test: (p) => p.commits >= 1000 },
  { id: "c100", group: "commits", for: "person", icon: "💯", name: "Centurion", tier: "silver", how: "100+ engine commits.", test: (p) => p.commits >= 100 },

  { id: "workhorse", for: "agent", icon: "🐎", name: "Workhorse", tier: "gold", how: "Named in more engine commits than any other model.", test: (m, c) => m.name === c.mostCommits },
  { id: "lifter", for: "agent", icon: "🏋️", name: "Heavy lifter", tier: "gold", how: "Its commits made the most functions native.", test: (m, c) => m.name === c.mostNative },
  { id: "pioneer-ai", for: "agent", icon: "🌅", name: "First on the scene", tier: "silver", how: "The first model named in an engine commit.", test: (m, c) => m.name === c.earliest },
  { id: "thinker", for: "agent", icon: "🧠", name: "Deep thinker", tier: "silver", how: "Ran at high reasoning effort.", test: (m) => (m.effort.high || 0) > 0 },
  { id: "conductor", for: "agent", icon: "🎼", name: "Conductor", tier: "gold", how: "Ran the lead thread for a fork train.", test: (m) => (m.roles.lead || 0) > 0 },
  { id: "batcher", for: "agent", icon: "📦", name: "Batch runner", tier: "bronze", how: "Ran five or more batches in separate threads.", test: (m) => (m.roles.batch || 0) >= 5 },
  { id: "repair", for: "agent", icon: "🔧", name: "Repair crew", tier: "bronze", how: "Took on five or more repair threads.", test: (m) => (m.roles.repair || 0) >= 5 },
  { id: "driver", for: "agent", icon: "🚂", name: "Train driver", tier: "silver", how: "Prepared a train of ready batches for main.", test: (m) => (m.roles.train || 0) > 0 },
  { id: "big-ai", for: "agent", icon: "💥", name: "Big landing", tier: "silver", how: "500+ functions made native in one commit.", test: (m) => m.biggest >= 500 },
  { id: "multi", for: "agent", icon: "🔀", name: "Harness hopper", tier: "bronze", how: "Ran in more than one harness.", test: (m) => Object.keys(m.harness).length >= 2 },
  { id: "kilo", for: "agent", icon: "🏆", name: "Thousand commits", tier: "gold", how: "Named in 1,000+ engine commits.", test: (m) => m.commits >= 1000 },
];

function awardBadges(data, config) {
  const people = {}, agents = {};
  const ctx = { creator: config.creator && config.creator.name, start: data.points[0].t };
  const models = Object.entries((data.agents || {}).models || {}).filter(([n]) => named(n)).map(([name, m]) => ({ name, ...m, roles: m.roles || {} }));
  const top = (k) => models.reduce((a, b) => (b[k] > a[k] ? b : a), models[0]).name;
  Object.assign(ctx, { mostCommits: top("commits"), mostNative: top("native"), earliest: models.reduce((a, b) => (b.first < a.first ? b : a), models[0]).name });
  const reached = {};
  const award = (subjects, kind, into) => {
    for (const s of subjects) {
      const seen = new Set();
      const all = BADGES.filter((b) => b.for === kind && b.test(s, ctx));
      for (const b of all) (reached[b.id] ||= []).push(s.name);
      into[s.name] = all.filter((b) => !b.group || (!seen.has(b.group) && seen.add(b.group)));
    }
  };
  award(data.contributors, "person", people);
  award(models, "agent", agents);
  return { people, agents, reached };
}

function badgeEl(b) {
  return el("span", { class: `badge tier-${b.tier}`, title: `${b.name}: ${b.how}`, tabindex: 0 }, el("i", { text: b.icon }), b.name);
}

function badgeWall(badges) {
  // The wall lists everyone who reached a badge, even when a profile shows only a higher tier of it.
  const holders = (b) => badges.reached[b.id] || [];
  const section = (kind, title) => [
    el("h3", { class: "sub-head", text: title }),
    el("div", { class: "wall" }, BADGES.filter((b) => b.for === kind).map((b) => {
      const who = holders(b);
      return el("div", { class: `wall-card tier-${b.tier} ${who.length ? "" : "locked"}` },
        el("div", { class: "w-icon", text: b.icon }),
        el("div", { class: "w-name", text: b.name }),
        el("div", { class: "w-how", text: b.how }),
        el("div", { class: "w-who", text: who.length ? who.join(", ") : "No one has earned this yet" }));
    })),
  ];
  $("#badge-wall").replaceChildren(...section("person", "Contributors"), ...section("agent", "Agents"));
}

/* ---------- Scroll reveal and stars ---------- */

const watchers = new Map();
const observer = new IntersectionObserver((entries) => {
  for (const e of entries) {
    if (!e.isIntersecting) continue;
    e.target.classList.add("in");
    const fn = watchers.get(e.target);
    if (fn) { watchers.delete(e.target); fn(); }
    observer.unobserve(e.target);
  }
}, { threshold: 0.15 });

function once(node, fn) {
  watchers.set(node, fn);
  observer.observe(node);
}

function reveal() {
  document.querySelectorAll(".reveal").forEach((n, i) => {
    n.style.transitionDelay = `${(i % 5) * 60}ms`;
    observer.observe(n);
  });
}

function stars() {
  const c = $("#stars");
  const ctx = c.getContext("2d");
  let list = [];
  const size = () => {
    const dpr = Math.min(2, devicePixelRatio || 1);
    c.width = innerWidth * dpr; c.height = innerHeight * dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    list = Array.from({ length: Math.round((innerWidth * innerHeight) / 9000) }, () => ({
      x: Math.random() * innerWidth, y: Math.random() * innerHeight * 0.85,
      r: Math.random() * 1.2 + 0.2, p: Math.random() * Math.PI * 2, s: 0.4 + Math.random() * 1.2,
    }));
  };
  const draw = (now) => {
    ctx.clearRect(0, 0, innerWidth, innerHeight);
    for (const s of list) {
      const a = 0.25 + 0.5 * (0.5 + 0.5 * Math.sin(s.p + (now / 1000) * s.s));
      ctx.fillStyle = `rgba(255, 236, 210, ${reduced ? 0.5 : a})`;
      ctx.beginPath(); ctx.arc(s.x, s.y, s.r, 0, Math.PI * 2); ctx.fill();
    }
    if (!reduced) requestAnimationFrame(draw);
  };
  size();
  addEventListener("resize", size);
  requestAnimationFrame(draw);
}

/* ---------- Start ---------- */

(async () => {
  stars();
  const { data, config } = await load();
  const d = derive(data, config);
  window.__data = data;
  wireLinks(config);
  hero(data, d);
  let chart = climb(data, config, d);
  playClimb(data, chart);
  stats(data, d);
  milestones(data, config, d);
  picks(data, config);
  systems(data, config, d);
  stackChart(data, config);
  const badges = awardBadges(data, config);
  creator(data, config, d, badges);
  road(data, config, d);
  $("#help-week").textContent = `${fmt(d.weekGain)}`;
  people(data, config, badges);
  agentsPanel(data, config, badges);
  badgeWall(badges);
  builtOn(config);
  left(data, config, d);
  landings(data, config, d);
  bugHunts(config);
  playtestFinds(config);
  downloads(data, config);
  tabs();
  reveal();
  $("#foot-data").textContent = `Counts from ${data.ref} at ${data.commit}, ${date(data.commit_time, { day: "numeric", month: "long", year: "numeric" })}. ` +
    "The repository's native-batches tool counts a function as native when typed Rust code registers its address.";
  let width = innerWidth;
  addEventListener("resize", () => {
    if (innerWidth === width) return;
    width = innerWidth;
    chart = climb(data, config, d);
    $("#climb-chart").classList.add("drawn");
    $("#reveal-rect").setAttribute("width", chart.W);
    stackChart(data, config);
    road(data, config, d);
  });
})();
