const { invoke } = window.__TAURI__.core;


charger.onclick = async () => {
 zone.innerHTML = await __TAURI__.core.invoke("chargercarnet")
}
valider.onclick = async () => {
  zone.innerHTML = await __TAURI__.core.invoke("ajout", {table: table.value, valeur: valeur.value})
}