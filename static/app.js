document.getElementById("btn").addEventListener("click", async () => {
  const name = document.getElementById("input_name").value;
  const score = document.getElementById("input_number").value;
  try {
    const response = await fetch(`/addscore/00/${name}/${score}`, { method: "POST" });
    if (response.ok) {
      console.log("Score added")
    } else {
      console.error("Failed to add Score")
    }
  } catch (err) {
    console.error("Network error: ", err);
  }
  const response = await fetch("/fetchscores");
  const scores = await response.json();
  console.log(scores);
  insertJson(scores, "score_table");
});

document.getElementById("fetch").addEventListener("click", async () => {
  const scores = await fetch("/fetchscores");
}
);

document.getElementById("minbtn").addEventListener("click", async () => {
  const res = await fetch("/minus");
  const data = await res.text();
  document.getElementById("output").textContent = data;
})

function insertJson(json) {
  const table = document.getElementById("score_table");

  // Clear existing rows (optional)
  table.querySelectorAll("tr.data-row").forEach(r => r.remove());

  json.forEach(item => {
    const row = document.createElement("tr");
    row.classList.add("data-row"); // for easier clearing next time

    Object.values(item).forEach(value => {
      const td = document.createElement("td");
      td.textContent = value;
      row.appendChild(td);
    });

    table.appendChild(row);
  });
}
