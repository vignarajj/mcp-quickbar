const { invoke } = window.__TAURI__.core;

let currentTool = null;
let currentResults = null;
let viewMode = 'ui'; // 'ui' or 'json'

// Status management
function setStatus(text, type = 'ready') {
  const statusText = document.getElementById('status-text');
  const statusDot = document.querySelector('.status-dot');

  statusText.textContent = text;
  statusDot.className = `status-dot ${type}`;
}

// Show/hide sections
function showToolSection(toolName, toolLabel) {
  currentTool = toolName;
  const toolSection = document.getElementById('tool-section');
  const toolTitle = document.getElementById('tool-title');
  const toolInput = document.getElementById('tool-input');

  toolTitle.textContent = toolLabel;
  toolSection.style.display = 'block';

  // Configure input based on tool
  if (toolName === 'web_search') {
    toolInput.placeholder = 'Enter search query...';
    toolInput.style.display = 'block';
  } else if (toolName === 'list_files') {
    toolInput.placeholder = 'Enter directory path (leave empty for home)...';
    toolInput.style.display = 'block';
    toolInput.value = ''; // Clear previous value
  } else {
    toolInput.style.display = 'none';
  }

  toolInput.focus();
}

// Format results based on tool type
function formatResults(data, tool) {
  if (!data.success) {
    return `<div class="result-item"><p style="color: #ff6b6b;"><strong>Error:</strong> ${data.error || 'Unknown error'}</p></div>`;
  }

  switch (tool) {
    case 'web_search':
      return formatWebSearchResults(data.data);
    case 'list_github_repos':
      return formatGitHubResults(data.data);
    case 'take_screenshot':
      return formatScreenshotResults(data.data);
    case 'list_files':
      return formatFileSystemResults(data.data);
    default:
      return `<div class="result-item"><p>${JSON.stringify(data.data, null, 2)}</p></div>`;
  }
}

function formatWebSearchResults(data) {
  if (!data.organic || data.organic.length === 0) {
    return '<div class="result-item"><p>No results found</p></div>';
  }

  return data.organic.slice(0, 5).map(result => `
    <div class="result-item">
      <h4>${result.title || 'No title'}</h4>
      <p>${result.snippet || 'No description'}</p>
      <p><strong>URL:</strong> <a href="${result.link}" target="_blank" style="color: var(--text-secondary);">${result.link}</a></p>
    </div>
  `).join('');
}

function formatGitHubResults(data) {
  const repos = data.repos;
  if (!repos || repos.length === 0) {
    return '<div class="result-item"><p>No repositories found</p></div>';
  }

  return `
    <div class="result-item">
      <p><strong>Total Repositories:</strong> ${data.count || repos.length}</p>
    </div>
    ${repos.slice(0, 20).map(repo => `
      <div class="result-item">
        <h4>${repo.name || 'Unnamed'}</h4>
        <p>${repo.description || 'No description'}</p>
        <p><strong>Language:</strong> ${repo.language || 'N/A'} | <strong>Stars:</strong> ${repo.stargazers_count || 0} | <strong>Forks:</strong> ${repo.forks_count || 0}</p>
        <p><strong>URL:</strong> <a href="${repo.html_url}" target="_blank" style="color: var(--text-secondary);">${repo.html_url}</a></p>
      </div>
    `).join('')}
    ${repos.length > 20 ? `<div class="result-item"><p><em>Showing 20 of ${repos.length} repositories. View JSON for all.</em></p></div>` : ''}
  `;
}

function formatScreenshotResults(data) {
  return `
    <div class="result-item">
      <h4>Screenshot Captured</h4>
      <p><strong>Format:</strong> ${data.format || 'PNG'}</p>
      <p><strong>Size:</strong> ${(data.size_bytes / 1024).toFixed(2)} KB</p>
      <p><strong>Screens:</strong> ${data.screen_count || 1}</p>
      <p style="margin-top: 0.5rem;"><em>Base64 image data available in JSON view</em></p>
    </div>
  `;
}

function formatFileSystemResults(data) {
  const folders = data.folders || [];
  const files = data.files || [];

  let html = `
    <div class="result-item">
      <h4>📁 ${data.current_path}</h4>
      <p><strong>Folders:</strong> ${data.total_folders} | <strong>Files:</strong> ${data.total_files}</p>
    </div>
  `;

  // Show folders first
  if (folders.length > 0) {
    html += '<div class="result-item"><h4>Folders</h4></div>';
    folders.forEach(folder => {
      const modifiedDate = folder.modified ? new Date(folder.modified * 1000).toLocaleDateString() : 'N/A';
      html += `
        <div class="result-item">
          <h4>📁 ${folder.name}</h4>
          <p><strong>Path:</strong> ${folder.path}</p>
          <p><strong>Modified:</strong> ${modifiedDate}</p>
        </div>
      `;
    });
  }

  // Then show files
  if (files.length > 0) {
    html += '<div class="result-item"><h4>Files</h4></div>';
    files.forEach(file => {
      const sizeKB = (file.size / 1024).toFixed(2);
      const modifiedDate = file.modified ? new Date(file.modified * 1000).toLocaleDateString() : 'N/A';
      html += `
        <div class="result-item">
          <h4>📄 ${file.name}</h4>
          <p><strong>Path:</strong> ${file.path}</p>
          <p><strong>Size:</strong> ${sizeKB} KB | <strong>Modified:</strong> ${modifiedDate}</p>
        </div>
      `;
    });
  }

  if (folders.length === 0 && files.length === 0) {
    html += '<div class="result-item"><p>Empty directory</p></div>';
  }

  return html;
}

function showResults(data) {
  currentResults = data;
  const resultsSection = document.getElementById('results-section');
  const resultsContent = document.getElementById('results-content');
  const resultsJson = document.getElementById('results-json');
  const jsonPre = document.getElementById('json-pre');

  resultsSection.style.display = 'block';

  // Update JSON view
  jsonPre.textContent = JSON.stringify(data, null, 2);

  // Update UI view
  resultsContent.innerHTML = formatResults(data, currentTool);

  // Show appropriate view
  if (viewMode === 'ui') {
    resultsContent.style.display = 'block';
    resultsJson.style.display = 'none';
  } else {
    resultsContent.style.display = 'none';
    resultsJson.style.display = 'block';
  }
}

function switchView(mode) {
  viewMode = mode;
  const uiBtn = document.getElementById('ui-view-btn');
  const jsonBtn = document.getElementById('json-view-btn');
  const resultsContent = document.getElementById('results-content');
  const resultsJson = document.getElementById('results-json');

  if (mode === 'ui') {
    uiBtn.classList.add('active');
    jsonBtn.classList.remove('active');
    resultsContent.style.display = 'block';
    resultsJson.style.display = 'none';
  } else {
    uiBtn.classList.remove('active');
    jsonBtn.classList.add('active');
    resultsContent.style.display = 'none';
    resultsJson.style.display = 'block';
  }
}

// Execute MCP tool
async function executeTool() {
  if (!currentTool) return;

  setStatus('Executing...', 'busy');

  const toolInput = document.getElementById('tool-input');
  const params = {};

  if (currentTool === 'web_search') {
    params.query = toolInput.value || 'test query';
  } else if (currentTool === 'list_files') {
    if (toolInput.value.trim()) {
      params.path = toolInput.value.trim();
    }
  }

  try {
    const response = await invoke('execute_mcp_tool', {
      tool: currentTool,
      params: params
    });

    console.log('Tool response:', response);
    showResults(response);
    setStatus('Success!', 'success');

    setTimeout(() => setStatus('Ready', 'ready'), 2000);
  } catch (error) {
    console.error('Error executing tool:', error);
    showResults({ success: false, data: {}, error: error.toString() });
    setStatus('Error', 'error');

    setTimeout(() => setStatus('Ready', 'ready'), 2000);
  }
}

// Window controls
async function minimizeToTray() {
  try {
    await invoke('hide_main_window');
  } catch (error) {
    console.error('Error hiding window:', error);
  }
}

// Event listeners
window.addEventListener('DOMContentLoaded', () => {
  // Quick action buttons
  const actionButtons = document.querySelectorAll('.action-btn');
  actionButtons.forEach(btn => {
    btn.addEventListener('click', () => {
      const tool = btn.dataset.tool;
      const label = btn.querySelector('.label').textContent;
      showToolSection(tool, label);
    });
  });

  // Execute button
  const executeBtn = document.getElementById('execute-btn');
  if (executeBtn) {
    executeBtn.addEventListener('click', executeTool);
  }

  // Tool input - execute on Enter
  const toolInput = document.getElementById('tool-input');
  if (toolInput) {
    toolInput.addEventListener('keypress', (e) => {
      if (e.key === 'Enter') {
        executeTool();
      }
    });
  }

  // View toggle buttons
  const uiViewBtn = document.getElementById('ui-view-btn');
  const jsonViewBtn = document.getElementById('json-view-btn');

  if (uiViewBtn) {
    uiViewBtn.addEventListener('click', () => switchView('ui'));
  }

  if (jsonViewBtn) {
    jsonViewBtn.addEventListener('click', () => switchView('json'));
  }

  // Minimize button
  const minimizeBtn = document.getElementById('minimize-btn');
  if (minimizeBtn) {
    minimizeBtn.addEventListener('click', minimizeToTray);
  }

  setStatus('Ready', 'ready');
  console.log('MCP QuickBar initialized');
});
