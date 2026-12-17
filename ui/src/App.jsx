import React, { useCallback, useEffect, useRef, useState } from 'react'
import { query } from './bridge.js'
import {
  IconBack,
  IconClose,
  IconForward,
  IconGlobe,
  IconPlus,
  IconReload,
  IconSearch,
  IconShield
} from './icons.jsx'

const EMPTY_STATE = {
  tabs: [],
  activeId: null,
  canGoBack: false,
  canGoForward: false,
  shields: { enabled: true, totalBlocked: 0, engine: 'basic', listsUpdatedAt: null }
}

const CHROME_HEIGHT = 92
const CHROME_HEIGHT_PANEL = 356

function displayTitle(tab) {
  if (!tab) return 'Nueva pestaña'
  if (!tab.url || tab.url === 'about:blank') return 'Nueva pestaña'
  const title = (tab.title || '').trim()
  if (title) return title
  try {
    const u = new URL(tab.url)
    return u.hostname.replace(/^www\./, '') || tab.url
  } catch {
    return 'Nueva pestaña'
  }
}

function hostOf(url) {
  try {
    return new URL(url).hostname.replace(/^www\./, '')
  } catch {
    return ''
  }
}

function formatDate(ms) {
  if (!ms) return ''
  try {
    return new Date(ms).toLocaleDateString('es', { day: '2-digit', month: 'short' })
  } catch {
    return ''
  }
}

function TabItem({ tab, active, onActivate, onClose }) {
  const label = displayTitle(tab)
  const hue = (tab.id * 57 + 15) % 360
  const initial = (hostOf(tab.url) || label || '?').slice(0, 1).toUpperCase()
  return (
    <div
      className={`tab ${active ? 'active' : ''}`}
      onMouseDown={(e) => {
        if (e.button === 0) onActivate(tab.id)
      }}
      title={tab.url ? `${label}\n${tab.url}` : label}
    >
      {tab.loading ? (
        <span className="tab-spinner" />
      ) : (
        <span
          className="favicon"
          style={{
            background: `linear-gradient(135deg, hsl(${hue} 85% 70%), hsl(${(hue + 45) % 360} 80% 55%))`
          }}
        >
          {initial}
        </span>
      )}
      <span className="title">{label}</span>
      <button
        className="close"
        aria-label="Cerrar pestaña"
        onMouseDown={(e) => e.stopPropagation()}
        onClick={(e) => {
          e.stopPropagation()
          onClose(tab.id)
        }}
      >
        <IconClose width={13} height={13} />
      </button>
    </div>
  )
}

export default function App() {
  const [state, setState] = useState(EMPTY_STATE)
  const [address, setAddress] = useState('')
  const [shieldsOpen, setShieldsOpen] = useState(false)
  const [toast, setToast] = useState('')
  const inputRef = useRef(null)
  const addressFocusedRef = useRef(false)
  const activeRef = useRef(null)
  const toastTimer = useRef(null)

  const activeTab = state.tabs.find((t) => t.id === state.activeId) || null
  activeRef.current = activeTab

  const showToast = useCallback((msg) => {
    setToast(msg)
    if (toastTimer.current) clearTimeout(toastTimer.current)
    toastTimer.current = setTimeout(() => setToast(''), 4000)
  }, [])

  const applyResult = useCallback((res) => {
    if (res && Array.isArray(res.tabs)) setState(res)
  }, [])

  const run = useCallback(
    async (cmd, args = {}) => {
      try {
        const res = await query(cmd, args)
        applyResult(res)
        return res
      } catch (err) {
        showToast(err?.message || String(err))
        return null
      }
    },
    [applyResult, showToast]
  )

  // Sondeo del estado al proceso Rust (pestañas, URL, escudos).
  useEffect(() => {
    let alive = true
    const refresh = async () => {
      try {
        const s = await query('state')
        if (alive) applyResult(s)
      } catch {
        // CEF aún no expone cefQuery o la ventana se está cerrando.
      }
    }
    refresh()
    const id = setInterval(refresh, 250)
    return () => {
      alive = false
      clearInterval(id)
    }
  }, [applyResult])

  // La barra de direcciones sigue a la pestaña activa salvo mientras se escribe.
  const shownUrl = activeTab && activeTab.url !== 'about:blank' ? activeTab.url || '' : ''
  useEffect(() => {
    if (!addressFocusedRef.current) setAddress(shownUrl)
  }, [shownUrl, state.activeId])

  const submitAddress = useCallback(async () => {
    const input = address.trim()
    if (!input) return
    addressFocusedRef.current = false
    inputRef.current?.blur()
    await run('navigate', { input })
  }, [address, run])

  const closeTab = useCallback(
    async (id) => {
      if (shieldsOpen) {
        setShieldsOpen(false)
        run('setChromeHeight', { height: CHROME_HEIGHT })
      }
      await run('closeTab', { id })
    },
    [run, shieldsOpen]
  )

  const toggleShieldsPanel = useCallback(async () => {
    const next = !shieldsOpen
    setShieldsOpen(next)
    await run('setChromeHeight', { height: next ? CHROME_HEIGHT_PANEL : CHROME_HEIGHT })
  }, [run, shieldsOpen])

  const toggleShields = useCallback(async () => {
    await run('toggleShields')
  }, [run])

  // Atajos cuando el foco está en la interfaz (pestañas / barra de direcciones).
  useEffect(() => {
    const onKey = (e) => {
      const ctrl = e.ctrlKey || e.metaKey
      const key = e.key.toLowerCase()
      if (ctrl && key === 'l') {
        e.preventDefault()
        inputRef.current?.focus()
        inputRef.current?.select()
      } else if (ctrl && key === 't') {
        e.preventDefault()
        run('newTab')
      } else if (ctrl && key === 'w') {
        e.preventDefault()
        if (activeRef.current) closeTab(activeRef.current.id)
      } else if (e.key === 'Escape') {
        if (shieldsOpen) {
          setShieldsOpen(false)
          run('setChromeHeight', { height: CHROME_HEIGHT })
        }
        inputRef.current?.blur()
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [run, closeTab, shieldsOpen])

  const shields = state.shields || EMPTY_STATE.shields
  const engineLabel = shields.engine === 'lists' ? 'EasyList · EasyPrivacy · uBO' : 'Lista básica integrada'
  const updated = formatDate(shields.listsUpdatedAt)

  return (
    <div className={`app ${shieldsOpen ? 'panel-open' : ''}`}>
      <div className="tabstrip">
        <div className="brand" title="Jupiter Rust · prototipo con CEF">
          <span className="planet" />
        </div>
        <div className="tabs">
          {state.tabs.map((tab) => (
            <TabItem
              key={tab.id}
              tab={tab}
              active={tab.id === state.activeId}
              onActivate={(id) => run('activateTab', { id })}
              onClose={closeTab}
            />
          ))}
        </div>
        <button className="new-tab" onClick={() => run('newTab')} title="Nueva pestaña (Ctrl+T)" aria-label="Nueva pestaña">
          <IconPlus width={15} height={15} />
        </button>
        <div className="tabstrip-spacer" />
        <span className="build-tag">Rust + CEF · prototipo</span>
      </div>

      <div className="toolbar">
        <button
          className="nav-btn"
          disabled={!state.canGoBack}
          onClick={() => run('back')}
          title="Atrás"
          aria-label="Atrás"
        >
          <IconBack />
        </button>
        <button
          className="nav-btn"
          disabled={!state.canGoForward}
          onClick={() => run('forward')}
          title="Adelante"
          aria-label="Adelante"
        >
          <IconForward />
        </button>
        <button className="nav-btn" onClick={() => run('reload')} title="Recargar" aria-label="Recargar">
          <IconReload />
        </button>

        <div className="address">
          <span className="scheme-icon">{/^https?:\/\//i.test(address) ? <IconGlobe width={14} height={14} /> : <IconSearch width={14} height={14} />}</span>
          <input
            ref={inputRef}
            value={address}
            spellCheck={false}
            autoComplete="off"
            placeholder="Busca o escribe una dirección"
            onChange={(e) => setAddress(e.target.value)}
            onFocus={(e) => {
              addressFocusedRef.current = true
              e.target.select()
            }}
            onBlur={() => {
              addressFocusedRef.current = false
              setAddress(shownUrl)
            }}
            onKeyDown={(e) => {
              if (e.key === 'Enter') submitAddress()
              if (e.key === 'Escape') {
                addressFocusedRef.current = false
                e.target.blur()
              }
            }}
          />
          {activeTab?.loading && <span className="address-loading" />}
        </div>

        <button
          className={`shields-btn ${shields.enabled ? '' : 'off'} ${shieldsOpen ? 'open' : ''}`}
          onClick={toggleShieldsPanel}
          title="Escudos"
          aria-label="Escudos"
        >
          <IconShield width={16} height={16} off={!shields.enabled} />
          <span className="badge">{shields.totalBlocked}</span>
        </button>

        {activeTab?.loading && <div className="progress" />}
      </div>

      {shieldsOpen && (
        <div className="shields-panel">
          <div className="panel-head">
            <div>
              <div className="panel-title">Escudos</div>
              <div className="panel-sub">Bloqueador de anuncios y rastreadores</div>
            </div>
            <button
              className={`switch ${shields.enabled ? 'on' : ''}`}
              role="switch"
              aria-checked={shields.enabled}
              onClick={toggleShields}
              aria-label="Activar o desactivar escudos"
            >
              <span className="knob" />
            </button>
          </div>
          <div className="panel-stats">
            <div className="stat-number">{shields.totalBlocked}</div>
            <div className="stat-label">peticiones bloqueadas desde que abriste Jupiter</div>
          </div>
          <div className="panel-meta">
            <span className="meta-pill">{engineLabel}</span>
            {updated && <span className="meta-date">Listas actualizadas: {updated}</span>}
            {shields.engine === 'basic' && (
              <span className="meta-date">Descargando listas de bloqueo en segundo plano…</span>
            )}
          </div>
        </div>
      )}

      {toast && <div className="toast">{toast}</div>}
    </div>
  )
}
