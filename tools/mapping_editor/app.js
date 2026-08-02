const PDF_WIDTH = 595;
const PDF_HEIGHT = 842;
const mappingUrl = "/mapping/pdf_fhir_mapping.json";
const assetVersion = String(Date.now());

const state = {
  mapping: null,
  pageIndex: 0,
  selectedId: null,
  query: "",
  dirty: false,
  drag: null,
  showFilledPreview: false,
};

const els = {
  pageSelect: document.querySelector("#pageSelect"),
  searchInput: document.querySelector("#searchInput"),
  filledPreviewToggle: document.querySelector("#filledPreviewToggle"),
  fieldList: document.querySelector("#fieldList"),
  pageTitle: document.querySelector("#pageTitle"),
  pageMeta: document.querySelector("#pageMeta"),
  pageImage: document.querySelector("#pageImage"),
  pageCanvas: document.querySelector("#pageCanvas"),
  overlayLayer: document.querySelector("#overlayLayer"),
  fileInput: document.querySelector("#fileInput"),
  downloadButton: document.querySelector("#downloadButton"),
  copyButton: document.querySelector("#copyButton"),
  saveState: document.querySelector("#saveState"),
  fieldId: document.querySelector("#fieldId"),
  fhirLinkId: document.querySelector("#fhirLinkId"),
  sourcePath: document.querySelector("#sourcePath"),
  pdfKey: document.querySelector("#pdfKey"),
  fieldType: document.querySelector("#fieldType"),
  fieldX: document.querySelector("#fieldX"),
  fieldY: document.querySelector("#fieldY"),
  fieldWidth: document.querySelector("#fieldWidth"),
};

function page() {
  return state.mapping.pages[state.pageIndex];
}

function fields() {
  const current = page();
  const query = state.query.trim().toLowerCase();
  if (!query) return current.fields;
  return current.fields.filter((field) => {
    return [field.id, field.fhirLinkId, field.sourcePath, field.pdfKey, field.type]
      .join(" ")
      .toLowerCase()
      .includes(query);
  });
}

function visibleFieldIds() {
  return new Set(fields().map((field) => field.id));
}

function selectedField() {
  return page().fields.find((field) => field.id === state.selectedId) || null;
}

function setSelected(id) {
  state.selectedId = id;
  renderFieldList();
  renderOverlay();
  renderForm();
}

function setDirty(value = true) {
  state.dirty = value;
  els.saveState.textContent = value ? "Unsaved" : "Saved";
  els.saveState.classList.toggle("dirty", value);
}

function setStatus(message, isError = false) {
  els.pageMeta.textContent = message;
  els.pageMeta.classList.toggle("error-text", isError);
}

function validateMappingJson(mapping) {
  if (!mapping || typeof mapping !== "object") {
    throw new Error("The selected file is not a JSON object.");
  }
  if (!Array.isArray(mapping.pages) || !mapping.pages.length) {
    throw new Error("The selected JSON must contain a non-empty pages array.");
  }
  mapping.pages.forEach((pdfPage, index) => {
    if (!Array.isArray(pdfPage.fields)) {
      throw new Error(`Page ${index + 1} has no fields array.`);
    }
  });
}

function renderPageOptions() {
  els.pageSelect.innerHTML = "";
  state.mapping.pages.forEach((pdfPage, index) => {
    const option = document.createElement("option");
    option.value = String(index);
    option.textContent = pdfPage.label || `Page ${pdfPage.pageIndex + 1}`;
    els.pageSelect.append(option);
  });
}

function renderPage() {
  const current = page();
  els.pageTitle.textContent = current.label || `Page ${current.pageIndex + 1}`;
  setStatus(`${current.fields.length} mapped fields, PDF point coordinates`);
  const preview = state.showFilledPreview
    ? current.previewFilled || filledPreviewPath(current)
    : current.preview;
  els.pageImage.src = `${preview}?v=${assetVersion}`;
  if (!current.fields.some((field) => field.id === state.selectedId)) {
    state.selectedId = current.fields[0]?.id || null;
  }
  renderFieldList();
  renderOverlay();
  renderForm();
}

function filledPreviewPath(pdfPage) {
  const pageNumber = Number(pdfPage.pageIndex ?? state.pageIndex) + 1;
  return `/templates/page_previews_cleaned/page_${pageNumber}.png`;
}

function renderFieldList() {
  els.fieldList.innerHTML = "";
  const visibleFields = fields();
  if (!visibleFields.length) {
    const empty = document.createElement("div");
    empty.className = "empty-state";
    empty.innerHTML = state.query.trim()
      ? `<strong>No matching fields</strong><span>Clear the search text to show all mapped fields on this page.</span>`
      : `<strong>No fields on this page</strong><span>The mapping JSON loaded, but this page has no field entries.</span>`;
    els.fieldList.append(empty);
    return;
  }

  visibleFields.forEach((field) => {
    const button = document.createElement("button");
    button.type = "button";
    button.className = `field-item${field.id === state.selectedId ? " active" : ""}`;
    button.innerHTML = `<strong>${escapeHtml(field.id)}</strong><span>${escapeHtml(field.sourcePath)} -> ${escapeHtml(field.fhirLinkId)}</span>`;
    button.addEventListener("click", () => setSelected(field.id));
    els.fieldList.append(button);
  });
}

function renderOverlay() {
  els.overlayLayer.innerHTML = "";
  const rect = els.pageImage.getBoundingClientRect();
  if (!rect.width || !rect.height) return;

  const scaleX = rect.width / PDF_WIDTH;
  const scaleY = rect.height / PDF_HEIGHT;

  page().fields.forEach((field) => {
    const marker = document.createElement("button");
    marker.type = "button";
    marker.className = `field-marker${field.id === state.selectedId ? " active" : ""}`;
    marker.dataset.label = `${field.id} (${field.x}, ${field.y})`;
    marker.style.left = `${field.x * scaleX}px`;
    marker.style.top = `${field.y * scaleY}px`;
    marker.style.width = `${Math.max(field.width * scaleX, 18)}px`;
    marker.addEventListener("pointerdown", (event) => startDrag(event, field));
    marker.addEventListener("click", () => setSelected(field.id));
    els.overlayLayer.append(marker);
  });
}

function renderForm() {
  const field = selectedField();
  const inputs = [
    els.fieldId,
    els.fhirLinkId,
    els.sourcePath,
    els.pdfKey,
    els.fieldType,
    els.fieldX,
    els.fieldY,
    els.fieldWidth,
  ];

  inputs.forEach((input) => {
    input.disabled = !field;
  });

  if (!field) {
    inputs.forEach((input) => {
      input.value = "";
    });
    els.copyButton.disabled = true;
    return;
  }

  els.copyButton.disabled = false;
  els.fieldId.value = field.id;
  els.fhirLinkId.value = field.fhirLinkId;
  els.sourcePath.value = field.sourcePath;
  els.pdfKey.value = field.pdfKey;
  els.fieldType.value = field.type;
  els.fieldX.value = field.x;
  els.fieldY.value = field.y;
  els.fieldWidth.value = field.width;
}

function updateSelectedField(key, value) {
  const field = selectedField();
  if (!field) return;

  if (key === "id") {
    state.selectedId = value;
  }

  field[key] = ["x", "y", "width"].includes(key) ? Number(value) : value;
  setDirty();
  renderFieldList();
  renderOverlay();
}

function updateSelectedCoordinates(x, y) {
  const field = selectedField();
  if (!field) return;

  field.x = Number(x.toFixed(1));
  field.y = Number(y.toFixed(1));
  els.fieldX.value = field.x;
  els.fieldY.value = field.y;
  setDirty();
  renderOverlay();
}

function pageScale() {
  const rect = els.pageImage.getBoundingClientRect();
  return {
    rect,
    scaleX: rect.width / PDF_WIDTH,
    scaleY: rect.height / PDF_HEIGHT,
  };
}

function startDrag(event, field) {
  event.preventDefault();
  event.stopPropagation();
  setSelected(field.id);

  const { rect, scaleX, scaleY } = pageScale();
  state.drag = {
    pointerId: event.pointerId,
    fieldId: field.id,
    startClientX: event.clientX,
    startClientY: event.clientY,
    startX: Number(field.x),
    startY: Number(field.y),
    scaleX,
    scaleY,
    rect,
  };

  event.currentTarget.classList.add("dragging");
  event.currentTarget.setPointerCapture(event.pointerId);
}

function moveDrag(event) {
  if (!state.drag || event.pointerId !== state.drag.pointerId) return;

  const field = selectedField();
  if (!field || field.id !== state.drag.fieldId) return;

  const dx = (event.clientX - state.drag.startClientX) / state.drag.scaleX;
  const dy = (event.clientY - state.drag.startClientY) / state.drag.scaleY;
  const nextX = Math.max(0, Math.min(PDF_WIDTH, state.drag.startX + dx));
  const nextY = Math.max(0, Math.min(PDF_HEIGHT, state.drag.startY + dy));
  updateSelectedCoordinates(nextX, nextY);
}

function endDrag(event) {
  if (!state.drag || event.pointerId !== state.drag.pointerId) return;
  document.querySelectorAll(".field-marker.dragging").forEach((marker) => {
    marker.classList.remove("dragging");
  });
  state.drag = null;
}

function nudgeSelected(event) {
  const field = selectedField();
  if (!field) return;

  const keys = {
    ArrowLeft: [-1, 0],
    ArrowRight: [1, 0],
    ArrowUp: [0, -1],
    ArrowDown: [0, 1],
  };
  const delta = keys[event.key];
  if (!delta) return;

  const activeTag = document.activeElement?.tagName?.toLowerCase();
  if (["input", "select", "textarea"].includes(activeTag)) return;

  event.preventDefault();
  const step = event.shiftKey ? 10 : 1;
  updateSelectedCoordinates(field.x + delta[0] * step, field.y + delta[1] * step);
}

function downloadJson() {
  const json = JSON.stringify(state.mapping, null, 2);
  const blob = new Blob([json], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = "pdf_fhir_mapping.json";
  link.click();
  URL.revokeObjectURL(url);
  setDirty(false);
}

async function copySelected() {
  const field = selectedField();
  if (!field) return;
  await navigator.clipboard.writeText(JSON.stringify(field, null, 2));
  els.copyButton.textContent = "Copied";
  window.setTimeout(() => {
    els.copyButton.textContent = "Copy Selected Field";
  }, 1200);
}

function loadJsonFile(file) {
  const reader = new FileReader();
  reader.addEventListener("load", () => {
    try {
      const mapping = JSON.parse(reader.result);
      validateMappingJson(mapping);
      state.mapping = mapping;
      state.pageIndex = 0;
      state.selectedId = state.mapping.pages[0]?.fields[0]?.id || null;
      state.query = "";
      els.searchInput.value = "";
      setDirty(false);
      renderPageOptions();
      els.pageSelect.value = "0";
      renderPage();
      setStatus(`Loaded ${file.name}: ${state.mapping.pages.length} pages, ${state.mapping.pages.reduce((sum, pdfPage) => sum + pdfPage.fields.length, 0)} fields`);
    } catch (error) {
      setStatus(`Could not load ${file.name}: ${error.message}`, true);
    } finally {
      els.fileInput.value = "";
    }
  });
  reader.addEventListener("error", () => {
    setStatus(`Could not read ${file.name}.`, true);
    els.fileInput.value = "";
  });
  reader.readAsText(file);
}

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function bindEvents() {
  els.pageSelect.addEventListener("change", () => {
    state.pageIndex = Number(els.pageSelect.value);
    state.selectedId = page().fields[0]?.id || null;
    renderPage();
  });

  els.searchInput.addEventListener("input", () => {
    state.query = els.searchInput.value;
    const ids = visibleFieldIds();
    if (!ids.has(state.selectedId)) {
      state.selectedId = fields()[0]?.id || null;
    }
    renderFieldList();
    renderOverlay();
    renderForm();
  });

  els.filledPreviewToggle.addEventListener("change", () => {
    state.showFilledPreview = els.filledPreviewToggle.checked;
    renderPage();
  });

  els.pageImage.addEventListener("load", renderOverlay);
  window.addEventListener("resize", renderOverlay);
  window.addEventListener("pointermove", moveDrag);
  window.addEventListener("pointerup", endDrag);
  window.addEventListener("pointercancel", endDrag);
  window.addEventListener("keydown", nudgeSelected);
  els.downloadButton.addEventListener("click", downloadJson);
  els.copyButton.addEventListener("click", copySelected);

  els.fileInput.addEventListener("change", () => {
    const file = els.fileInput.files?.[0];
    if (file) {
      setStatus(`Loading ${file.name}...`);
      loadJsonFile(file);
    }
  });

  els.fieldId.addEventListener("input", () => updateSelectedField("id", els.fieldId.value));
  els.fhirLinkId.addEventListener("input", () => updateSelectedField("fhirLinkId", els.fhirLinkId.value));
  els.sourcePath.addEventListener("input", () => updateSelectedField("sourcePath", els.sourcePath.value));
  els.pdfKey.addEventListener("input", () => updateSelectedField("pdfKey", els.pdfKey.value));
  els.fieldType.addEventListener("input", () => updateSelectedField("type", els.fieldType.value));
  els.fieldX.addEventListener("input", () => updateSelectedField("x", els.fieldX.value));
  els.fieldY.addEventListener("input", () => updateSelectedField("y", els.fieldY.value));
  els.fieldWidth.addEventListener("input", () => updateSelectedField("width", els.fieldWidth.value));
}

async function init() {
  bindEvents();
  const response = await fetch(mappingUrl);
  if (!response.ok) {
    throw new Error(`Could not load ${mappingUrl} (${response.status}). Start the local server from the FHIR folder.`);
  }
  state.mapping = await response.json();
  validateMappingJson(state.mapping);
  state.selectedId = state.mapping.pages[0]?.fields[0]?.id || null;
  setDirty(false);
  renderPageOptions();
  renderPage();
}

init().catch((error) => {
  els.pageTitle.textContent = "Mapping could not be loaded";
  els.pageMeta.textContent = error.message;
  els.fieldList.innerHTML = `<div class="empty-state"><strong>Nothing loaded</strong><span>Run: cd "/Users/monikam/Documents/New project/FHIR" then python3 -m http.server 8001 and open http://localhost:8001/tools/mapping_editor/</span></div>`;
});
