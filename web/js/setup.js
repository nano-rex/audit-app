async function loadLocations() {
  if (!selectedLocationOutlet) {
    setHtml("[data-location-records]", `<section class="admin-group"><ul><li><b>No outlet selected</b><span>Create an outlet first.</span></li></ul></section>`);
    return;
  }
  setLoading("[data-location-records]", "Loading locations…");
  const response = await authFetch(`/api/locations?outlet=${encodeURIComponent(selectedLocationOutlet)}`);
  const data = await response.json();
  locationCache = data.items;
  renderLocations();
}

function renderLocations() {
  const page = paginateList("locations", locationCache, selectedLocationOutlet, renderLocations);
  setHtml("[data-location-records]", (page.items.length
    ? `<section class="admin-group"><ul>${page.items.map(locationRow).join("")}</ul></section>`
    : `<section class="admin-group"><ul><li><b>No locations</b><span>Add a location for this outlet.</span></li></ul></section>`) + page.controls);
}

async function loadZones() {
  setLoading("[data-zone-records]", "Loading zones…");
  if (!selectedZoneOutlet) {
    const response = await authFetch("/api/zones");
    const data = await response.json();
    zoneCache = data.items || [];
    renderZones();
    return;
  }
  const response = await authFetch(`/api/zones?outlet=${encodeURIComponent(selectedZoneOutlet)}`);
  const data = await response.json();
  zoneCache = [
    ...zoneCache.filter((zone) => zone.outlet_code !== selectedZoneOutlet),
    ...data.items,
  ];
  renderZones();
}

function renderZones() {
  const rows = zoneCache.filter((row) => !selectedZoneOutlet || row.outlet_code === selectedZoneOutlet);
  const page = paginateList("zones", rows, selectedZoneOutlet, renderZones);
  const outlets = [...new Set(page.items.map((row) => row.outlet_code))];
  setHtml("[data-zone-records]", (page.items.length
    ? outlets.map((outlet) => `<section class="admin-group"><h3>${escapeHtml(outlet)}</h3><ul>${page.items.filter((row) => row.outlet_code === outlet).map(zoneRow).join("")}</ul></section>`).join("")
    : `<section class="admin-group"><ul><li><b>No zones</b><span>Add a zone for this outlet.</span></li></ul></section>`) + page.controls);
}

async function populateLocationEquipmentSelect(locationName = "") {
  const form = document.getElementById("location-form");
  const response = await authFetch(`/api/equipment?view=brief&outlet=${encodeURIComponent(selectedLocationOutlet)}`);
  const data = await response.json();
  const here = (item) => (item.location || item.zone || "") === locationName;
  // Items already in this location first, then the rest by name.
  const items = [...data.items].sort((a, b) => Number(here(b)) - Number(here(a)) || String(a.name || "").localeCompare(String(b.name || "")));
  form.querySelector("[data-location-asset-filter]").value = "";
  setHtml("[data-location-asset-options]", items.length ? items.map((item) => {
    const label = item.name || item.asset_id || item.code || `Item ${item.id}`;
    const elsewhere = !here(item) && (item.location || item.zone) ? `Now in ${item.location || item.zone}` : "";
    return `<label class="zone-location-option"><input type="checkbox" name="equipmentIds" value="${item.id}"${here(item) && locationName ? " checked" : ""}>
      <span>${escapeHtml(label)}</span><small>${escapeHtml([item.code || item.asset_id || "", elsewhere].filter(Boolean).join(" · "))}</small></label>`;
  }).join("") : `<p class="muted">No assets are registered for this outlet.</p>`);
  updateLocationAssetCount();
}

function updateLocationAssetCount() {
  const form = document.getElementById("location-form");
  setText("[data-location-asset-count]", String(form.querySelectorAll('[data-location-asset-options] input:checked').length));
}

document.querySelector("[data-location-asset-filter]")?.addEventListener("input", (event) => {
  const text = event.target.value.trim().toLowerCase();
  document.querySelectorAll("[data-location-asset-options] label").forEach((label) => {
    label.hidden = Boolean(text) && !label.textContent.toLowerCase().includes(text);
  });
});
document.querySelector("[data-location-asset-options]")?.addEventListener("change", updateLocationAssetCount);

async function populateZoneLocationSelect(selectedLocations = []) {
  const form = document.getElementById("zone-form");
  const response = await authFetch(`/api/locations?outlet=${encodeURIComponent(selectedZoneOutlet)}`);
  const data = await response.json();
  const selected = new Set(selectedLocations);
  const currentZoneId = formValue(form, "zoneId", "");
  const zonesForOutlet = zoneCache.filter((zone) => zone.outlet_code === selectedZoneOutlet);
  const assignedByOtherZone = new Map();
  zonesForOutlet.forEach((zone) => {
    if (String(zone.id) === String(currentZoneId)) return;
    (zone.locations || []).forEach((location) => assignedByOtherZone.set(location, zone.name));
  });
  const container = document.querySelector("[data-zone-location-options]");
  if (!container) return;
  container.innerHTML = data.items.length
    ? data.items.map((location) => {
      const assignedZone = assignedByOtherZone.get(location.name);
      const disabled = Boolean(assignedZone);
      return `
        <label class="zone-location-option ${disabled ? "disabled" : ""}">
          <input type="checkbox" name="zoneLocations" value="${escapeAttr(location.name)}" ${selected.has(location.name) ? "checked" : ""} ${disabled ? "disabled" : ""}>
          <span>${escapeHtml(location.name)}</span>
          ${disabled ? `<small>Used in ${escapeHtml(assignedZone)}</small>` : ""}
        </label>
      `;
    }).join("")
    : `<p class="muted">No locations are set up for this outlet.</p>`;
}
async function loadSetup() {
  ["[data-department-records]", "[data-outlet-records]", "[data-role-records]", "[data-priority-records]", "[data-audit-type-records]"].forEach((selector) => setLoading(selector, "Loading setup data…"));
  document.querySelectorAll("[data-super-only-setting]").forEach((panel) => { panel.hidden = currentUser?.role !== "Super"; });
  document.querySelectorAll("[data-company-admin-setting]").forEach((panel) => { panel.hidden = !["Admin", "Super"].includes(currentUser?.role); });
  const response = await authFetch("/api/setup");
  const data = await response.json();
  setupOptions.departments = data.departments.map((row) => row.code);
  // Asset types took the place of categories: every type in use, and the variable asset types.
  setupOptions.assetTypes = data.assetTypes || [];
  setupOptions.variableTypes = data.variableTypes || [];
  setupOptions.outlets = data.outlets.map((row) => row.code);
  setupOptions.zones = data.zones || [];
  setupOptions.roles = (data.roles || []).map((row) => row.name);
  setupOptions.priorities = (data.priorities || []).filter((row) => row.active).map((row) => row.name);
  setupOptions.auditTypes = (data.auditTypes || []).filter((row) => row.active).map((row) => row.name);
  setupOptions.settings = data.settings || {};
  setupOptions.tabs = data.tabs || allTabs;
  departmentCache = data.departments;
  outletCache = data.outlets;
  zoneCache = data.zones || [];
  roleCache = data.roles || [];
  setupOptions.changeRecords = data.changeRecords || [];
  priorityCache = data.priorities || [];
  auditTypeCache = data.auditTypes || [];
  selectedLocationOutlet = selectedLocationOutlet || setupOptions.outlets[0] || "";
  updateUserFilterSelects();
  updateUserRoleSelects();
  renderDepartments();
  renderOutlets();
  renderRoles();
  renderPriorities();
  renderAuditTypes();
  populateSettingsForms();
  updateLocationOutletSelect();
  updateZoneOutletSelect();
  initStandardChecklistSetup();
}

// ---- Standard Checklist (per outlet): the monthly audit's criteria and their attached assets ----
let checklistSetupData = null;
let checklistSetupAssets = [];

function initStandardChecklistSetup() {
  const select = document.querySelector("[data-checklist-outlet]");
  if (!select) return;
  updateSelectOptions(select, setupOptions.outlets || [], true, "Select outlet");
  if (!select.dataset.wired) {
    select.dataset.wired = "1";
    select.addEventListener("change", () => loadStandardChecklistSetup(select.value));
    document.querySelector("[data-checklist-rebuild]")?.addEventListener("click", rebuildStandardChecklistSetup);
    const records = document.querySelector("[data-checklist-records]");
    records?.addEventListener("click", onChecklistRecordsClick);
    records?.addEventListener("change", onChecklistRecordsChange);
  }
}

async function loadStandardChecklistSetup(outlet) {
  const records = document.querySelector("[data-checklist-records]");
  const rebuild = document.querySelector("[data-checklist-rebuild]");
  setText("[data-checklist-message]", "");
  if (!outlet) { checklistSetupData = null; if (rebuild) rebuild.hidden = true; if (records) records.innerHTML = ""; return; }
  if (rebuild) rebuild.hidden = false;
  if (records) records.innerHTML = `<p class="muted">Loading…</p>`;
  try {
    const [checklist, equipment] = await Promise.all([
      authFetch(`/api/setup/standard-checklist?outlet=${encodeURIComponent(outlet)}`).then((response) => response.json()),
      authFetch(`/api/equipment?outlet=${encodeURIComponent(outlet)}&view=inspection`).then((response) => response.json()),
    ]);
    checklistSetupData = checklist;
    checklistSetupAssets = (equipment.items || []).map((row) => ({ id: row.id, name: row.name || row.asset_id || `Asset ${row.id}`, type: row.type || row.equipment_type || "" }));
    renderStandardChecklistSetup();
  } catch (error) {
    if (records) records.innerHTML = `<p class="muted">${escapeHtml(error.message || "Could not load the checklist.")}</p>`;
  }
}

function findChecklistItem(itemKey) {
  for (const section of checklistSetupData?.sections || []) {
    for (const sub of section.subsections || []) {
      const found = (sub.items || []).find((item) => item.key === itemKey);
      if (found) return found;
    }
  }
  return null;
}

function currentChecklistIds(itemKey) {
  return (findChecklistItem(itemKey)?.assets || []).map((asset) => asset.id);
}

function checklistSetupItemRow(item) {
  const attached = new Set((item.assets || []).map((asset) => asset.id));
  const available = checklistSetupAssets.filter((asset) => !attached.has(asset.id));
  return `
    <div class="checklist-item-row" data-checklist-item="${escapeAttr(item.key)}">
      <div class="checklist-item-head"><b>${escapeHtml(item.label)}</b> <small class="muted">${escapeHtml(item.description || "")}</small></div>
      <div class="checklist-chips">
        ${(item.assets || []).length
          ? (item.assets || []).map((asset) => `<span class="chip">${escapeHtml(asset.name)}${asset.type ? ` <small>· ${escapeHtml(asset.type)}</small>` : ""} <button type="button" class="chip-remove" data-remove-asset="${asset.id}" aria-label="Remove">×</button></span>`).join(" ")
          : `<span class="muted">No assets attached</span>`}
      </div>
      <select data-add-asset aria-label="Add asset to ${escapeAttr(item.label)}">
        <option value="">Add asset…</option>
        ${available.map((asset) => `<option value="${asset.id}">${escapeHtml(asset.name)}${asset.type ? ` · ${escapeHtml(asset.type)}` : ""}</option>`).join("")}
      </select>
    </div>`;
}

function renderStandardChecklistSetup() {
  const records = document.querySelector("[data-checklist-records]");
  if (!records) return;
  if (!checklistSetupData) { records.innerHTML = ""; return; }
  // One list of areas: the front-of-house / back-of-house split is not shown.
  const subsections = (checklistSetupData.sections || []).flatMap((section) => section.subsections || []);
  records.innerHTML = `<section class="checklist-section">${subsections.map((sub) => `
        <div class="checklist-subsection">
          <h4>${escapeHtml(sub.label)}</h4>
          ${(sub.items || []).map((item) => checklistSetupItemRow(item)).join("")}
        </div>`).join("")}
    </section>`;
}

async function saveChecklistItem(itemKey, equipmentIds) {
  const outlet = document.querySelector("[data-checklist-outlet]")?.value;
  if (!outlet) return;
  try {
    checklistSetupData = await requestJson("/api/setup/standard-checklist", "PATCH", { outlet, itemKey, equipmentIds });
    renderStandardChecklistSetup();
    setText("[data-checklist-message]", "Saved.");
  } catch (error) {
    setText("[data-checklist-message]", error.message || "Could not save.");
  }
}

function onChecklistRecordsClick(event) {
  const remove = event.target.closest("[data-remove-asset]");
  if (!remove) return;
  const itemKey = remove.closest("[data-checklist-item]")?.dataset.checklistItem;
  if (!itemKey) return;
  const ids = currentChecklistIds(itemKey).filter((id) => String(id) !== remove.dataset.removeAsset);
  saveChecklistItem(itemKey, ids);
}

function onChecklistRecordsChange(event) {
  const add = event.target.closest("[data-add-asset]");
  if (!add || !add.value) return;
  const itemKey = add.closest("[data-checklist-item]")?.dataset.checklistItem;
  if (!itemKey) return;
  const ids = [...new Set([...currentChecklistIds(itemKey), Number(add.value)])];
  saveChecklistItem(itemKey, ids);
}

async function rebuildStandardChecklistSetup() {
  const outlet = document.querySelector("[data-checklist-outlet]")?.value;
  if (!outlet || !confirm("Replace this outlet's checklist asset attachments with a fresh auto-attach from the asset register?")) return;
  try {
    checklistSetupData = await requestJson("/api/setup/standard-checklist/rebuild", "POST", { outlet });
    renderStandardChecklistSetup();
    setText("[data-checklist-message]", "Re-attached from the asset register.");
  } catch (error) {
    setText("[data-checklist-message]", error.message || "Could not rebuild.");
  }
}

function renderPriorities() {
  setHtml("[data-priority-records]", priorityCache.length
    ? priorityCache.map(priorityRow).join("")
    : `<article><div><b>No priorities</b><span>Add priority wording, classification, and due days.</span></div></article>`);
}

function renderAuditTypes() {
  setHtml("[data-audit-type-records]", auditTypeCache.length
    ? auditTypeCache.map(auditTypeRow).join("")
    : `<article><div><b>No audit types</b><span>Add audit types for new audit records.</span></div></article>`);
}

function populateSettingsForms() {
  const getSetting = (key, fallback = "") => setupOptions.settings[key] ?? fallback;
  const scoring = {
    passMark: getSetting("scoring.passMark", 70),
    weightingMode: getSetting("scoring.weighting", "Equal"),
    ratingBands: {
      excellent: getSetting("scoring.excellentBand", 90),
      good: getSetting("scoring.goodBand", 70),
      needsImprovement: getSetting("scoring.belowBand", 60),
    },
  };
  const report = {
    appTitle: getSetting("report.appTitle", brandingDefaults.appTitle),
    appSubtitle: getSetting("report.appSubtitle", brandingDefaults.appSubtitle),
    businessUnitLabel: getSetting("report.businessUnitLabel", brandingDefaults.businessUnitLabel),
    reportHeading: getSetting("report.reportHeading", "audit report"),
    loginTitle: getSetting("report.loginTitle", brandingDefaults.loginTitle),
    companyName: getSetting("report.companyName", brandingDefaults.businessUnitLabel),
    departmentHeader: getSetting("report.departmentHeader", "Facilities Department"),
    logoUrl: getSetting("report.logoUrl", ""),
  };
  const scoringForm = document.getElementById("scoring-settings-form");
  if (scoringForm) {
    scoringForm.elements.passMark.value = scoring.passMark ?? 70;
    scoringForm.elements.excellentFrom.value = scoring.ratingBands?.excellent ?? 90;
    scoringForm.elements.goodFrom.value = scoring.ratingBands?.good ?? 75;
    scoringForm.elements.needsImprovementFrom.value = scoring.ratingBands?.needsImprovement ?? 60;
  }
  const systemForm = document.getElementById("system-settings-form");
  if (systemForm) {
    systemForm.elements.appTitle.value = report.appTitle;
    systemForm.elements.appSubtitle.value = report.appSubtitle;
    systemForm.elements.businessUnitLabel.value = report.businessUnitLabel;
    systemForm.elements.reportHeading.value = report.reportHeading;
    systemForm.elements.loginTitle.value = report.loginTitle;
    systemForm.elements.companyName.value = report.companyName || "Ottotree";
    systemForm.elements.departmentHeader.value = report.departmentHeader || "Facilities Department";
    systemForm.elements.logoUrl.value = report.logoUrl || "";
    renderReportLogo();
  }
  const featureForm = document.getElementById("feature-visibility-form");
  if (featureForm) {
    featureForm.elements.findingsEnabled.checked = setupOptions.settings["system.findingsEnabled"] !== false;
    featureForm.elements.requirePhotoEveryAsset.checked = setupOptions.settings["system.requirePhotoEveryAsset"] === true;
  }
}

async function loadUsers() {
  const response = await authFetch("/api/users");
  const data = await response.json();
  userCache = data.items;
  renderUsers();
  if (activeUserSection === "organization") renderOrganization();
}

function renderDepartments() {
  const search = departmentFilters.search.toLowerCase();
  const rows = departmentCache.filter((row) => [row.code, row.description, row.responsibilities].join(" ").toLowerCase().includes(search));
  setHtml("[data-department-records]", rows.length
    ? `<section class="department-grid" aria-label="Departments">${rows.map(departmentRow).join("")}</section>`
    : `<section class="admin-group"><ul><li><b>No departments found</b><span>Adjust search or add a department.</span></li></ul></section>`);
}

function renderOutlets() {
  const search = outletFilters.search.toLowerCase();
  const rows = outletCache.filter((row) => [row.code, row.location, row.description].join(" ").toLowerCase().includes(search));
  const page = paginateList("outlets", rows, outletFilters, renderOutlets);
  setHtml("[data-outlet-records]", (rows.length
    ? `<section class="admin-group"><ul>${page.items.map(outletRow).join("")}</ul></section>`
    : `<section class="admin-group"><ul><li><b>No outlets found</b><span>Adjust search or add an outlet.</span></li></ul></section>`) + page.controls);
}

function updateUserFilterSelects() {
  updateSelectOptions(document.getElementById("user-filter-department"), setupOptions.departments, true, "All departments");
  document.getElementById("user-filter-department").value = userFilters.department;
  updateSelectOptions(document.getElementById("user-filter-role"), setupOptions.roles || [], true, "All roles");
  document.getElementById("user-filter-role").value = userFilters.role;
}

function updateUserRoleSelects() {
  document.querySelectorAll('select[name="role"]').forEach((select) => {
    updateSelectOptions(select, setupOptions.roles || ["Super"], true, "Select role");
  });
}

function renderRoles() {
  const search = roleFilters.search.toLowerCase();
  const rows = roleCache.filter((row) => [row.name, row.description, (row.permissions || []).join(" ")].join(" ").toLowerCase().includes(search));
  setHtml("[data-role-records]", rows.length
    ? `<section class="admin-group"><ul>${rows.map(roleRow).join("")}</ul></section>`
    : `<section class="admin-group"><ul><li><b>No roles found</b><span>Add a role to assign non-admin access.</span></li></ul></section>`);
}

function renderUsers() {
  const search = userFilters.search.toLowerCase();
  const rows = userCache.filter((row) => {
    const haystack = [row.name, row.email, row.role, row.department, row.title, row.responsibilities].join(" ").toLowerCase();
    return (!search || haystack.includes(search))
      && (!userFilters.role || row.role === userFilters.role)
      && (!userFilters.department || row.department === userFilters.department);
  });
  setHtml("[data-users]", rows.length
    ? `<div class="users-table-wrap"><table class="users-table"><thead><tr><th>User</th><th class="user-email">Email</th><th class="user-department">Department</th><th>Role</th><th>Status</th><th class="user-login">Last login</th><th>Actions</th></tr></thead><tbody>${rows.map(userRow).join("")}</tbody></table></div>`
    : `<article><div><b>No users found</b><span>Adjust filters or add a user.</span></div></article>`);
}
