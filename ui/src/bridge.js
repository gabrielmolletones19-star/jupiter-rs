// Puente entre la UI React y el proceso principal en Rust (CEF Message Router).
// En el navegador real `window.cefQuery` lo inyecta CEF; fuera de CEF falla con un error claro.

export function query(cmd, args = {}) {
  return new Promise((resolve, reject) => {
    const cefQuery = window.cefQuery
    if (typeof cefQuery !== 'function') {
      reject(new Error('cefQuery no disponible (¿estás abriendo la UI fuera de CEF?)'))
      return
    }
    cefQuery({
      request: JSON.stringify({ cmd, ...args }),
      persistent: false,
      onSuccess: (response) => {
        try {
          resolve(JSON.parse(response))
        } catch {
          resolve(response)
        }
      },
      onFailure: (code, message) => reject(new Error(`cefQuery ${code}: ${message}`))
    })
  })
}
