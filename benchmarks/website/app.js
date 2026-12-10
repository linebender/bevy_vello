const chart = document.querySelector('#chart');

function formatMs(value) {
  return `${new Intl.NumberFormat(undefined, { maximumFractionDigits: 2 }).format(value)} ms`;
}

function renderBar(value, maximum, parser) {
  const line = document.createElement('div');
  line.className = 'bar-line';
  const names = { halo: 'Median', shell: '95th percentile' };
  line.setAttribute('aria-label', `${names[parser]}: ${formatMs(value)}`);
  const rail = document.createElement('span');
  rail.className = 'bar-rail';
  const fill = document.createElement('span');
  fill.className = `bar ${parser}`;
  fill.style.width = `${maximum > 0 ? value / maximum * 100 : 0}%`;
  rail.append(fill);
  const label = document.createElement('span');
  label.className = 'bar-value';
  label.textContent = formatMs(value);
  line.append(rail, label);
  return line;
}


const buttons = [...document.querySelectorAll('#benchmark button')];
const fixtures = {
  Text: 'Static labels using the bundled font',
  SVG: 'Instances of the Ghostscript tiger',
  Lottie: 'Playing instances of the animated tiger',
  Scene: 'Rounded rectangles rebuilt each frame',
};

function median(values) {
  const sorted = values.toSorted((a, b) => a - b);
  return (sorted[Math.floor((sorted.length - 1) / 2)] + sorted[Math.floor(sorted.length / 2)]) / 2;
}

async function start() {
  const response = await fetch('results.json');
  if (!response.ok) throw Error('HTTP ' + response.status);
  const report = await response.json();
  if (report.schema !== 1 || !report.results.length || report.results.some(row =>
    !Object.hasOwn(fixtures, row.workload) || !Number.isInteger(row.entities) ||
    ![row.median_ms, row.p95_ms].every(ms => Number.isFinite(ms) && ms >= 0))) {
    throw Error('Unexpected benchmark data');
  }
  document.querySelector('#cpu-model').textContent =
    [report.adapter, report.backend, report.resolution.join(' × ')].join(' · ');
  document.querySelector('#updated').textContent =
    new Date(report.generated_at_unix_seconds * 1000).toISOString().slice(0, 10);
  function show(selected) {
    const kind = selected.textContent;
    for (const button of buttons) button.setAttribute('aria-pressed', String(button === selected));
    document.querySelector('#page-title').textContent = fixtures[kind];
    document.querySelector('#chart-title').textContent = 'Frame intervals · median across ' + report.trials + ' trials';
    const rows = report.results.filter(row => row.workload === kind);
    const counts = [...new Set(rows.map(row => row.entities))].sort((a, b) => a - b);
    const summaries = counts.map(count => {
      const runs = rows.filter(row => row.entities === count);
      return {count, typical: median(runs.map(r => r.median_ms)), tail: median(runs.map(r => r.p95_ms))};
    });
    const max = Math.max(...summaries.map(row => row.tail));
    chart.replaceChildren();
    for (const {count, typical, tail} of summaries) {
      const row = document.createElement('div');
      row.className = 'chart-row';
      const label = document.createElement('strong');
      label.textContent = count + (count === 1 ? ' entity' : ' entities');
      const bars = document.createElement('div');
      bars.className = 'bars';
      bars.append(renderBar(typical, max, 'halo'), renderBar(tail, max, 'shell'));
      row.append(label, bars);
      chart.append(row);
    }
  }
  for (const button of buttons) button.onclick = () => show(button);
  show(buttons[0]);
}
start().catch(error => {
  chart.textContent = 'Results could not be loaded: ' + error.message;
  document.querySelector('#cpu-model').textContent = 'Unavailable';
});
