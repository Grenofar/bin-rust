const { invoke } = window.__TAURI__.core;


afficher.onclick = async () => {
 zonetemp.innerHTML = await __TAURI__.core.invoke("guitemp") 
}