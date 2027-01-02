import { watch } from 'vue'

const translatedAttributes = ['aria-label', 'title', 'placeholder', 'alt'] as const

export default defineNuxtPlugin((nuxtApp) => {
  const d = useDash()
  const sourceText = new WeakMap<Text, string>()
  const lastText = new WeakMap<Text, string>()
  const textNodes = new Set<Text>()
  const sourceAttributes = new WeakMap<Element, Map<string, string>>()
  const lastAttributes = new WeakMap<Element, Map<string, string>>()
  const elements = new Set<Element>()
  let observer: MutationObserver | undefined

  function lookup(source: string): string {
    const language = d.settings.value.language
    if (language === 'ru') return source
    const catalog = d.status.value?.translations?.[language]
    if (!catalog) return source
    const normalized = source.replace(/\s+/g, ' ').trim()
    const exact = catalog[normalized]
    if (exact) return exact
    const pattern = normalized.replace(/\b\d+(?:[.,]\d+)?%?/g, '{}')
    if (catalog[pattern]) return catalog[pattern]
    // Support interpolated Vue labels such as "Show CPU" against catalog
    // entries like "Показывать {}" without hard-coding every sensor name.
    for (const [key, translated] of Object.entries(catalog)) {
      if (!key.includes('{}')) continue
      const escaped = key.split('{}').map(part => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'))
      const match = new RegExp(`^${escaped.join('(.+?)')}$`).exec(normalized)
      if (!match) continue
      let output = translated
      for (let index = 1; index < match.length; index++) output = output.replace('{}', match[index] ?? '')
      return output
    }
    return source
  }

  function translateText(node: Text) {
    if (!node.isConnected || node.parentElement?.closest('script,style,svg')) return
    textNodes.add(node)
    const current = node.data
    const previous = lastText.get(node)
    if (!sourceText.has(node) || (previous !== undefined && current !== previous)) {
      sourceText.set(node, current)
    }
    const original = sourceText.get(node) ?? current
    const leading = original.match(/^\s*/)?.[0] ?? ''
    const trailing = original.match(/\s*$/)?.[0] ?? ''
    const body = original.trim()
    if (!body) return
    const result = leading + lookup(body) + trailing
    lastText.set(node, result)
    if (current !== result) node.data = result
  }

  function translateAttributes(element: Element) {
    if (!(element instanceof HTMLElement || element instanceof SVGElement)) return
    elements.add(element)
    let originals = sourceAttributes.get(element)
    let last = lastAttributes.get(element)
    if (!originals) { originals = new Map(); sourceAttributes.set(element, originals) }
    if (!last) { last = new Map(); lastAttributes.set(element, last) }
    for (const name of translatedAttributes) {
      const current = element.getAttribute(name)
      if (current === null) continue
      const previous = last.get(name)
      if (!originals.has(name) || (previous !== undefined && current !== previous)) originals.set(name, current)
      const original = originals.get(name) ?? current
      const result = lookup(original)
      last.set(name, result)
      if (current !== result) element.setAttribute(name, result)
    }
  }

  function translateTree(root: ParentNode = document.body) {
    const visit = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
    let node: Node | null
    while ((node = visit.nextNode())) if (node instanceof Text) translateText(node)
    if (root instanceof Element) translateAttributes(root)
    root.querySelectorAll?.('*').forEach(translateAttributes)
  }

  function applyLanguage() {
    const language = d.settings.value.language
    document.documentElement.lang = language
    document.documentElement.dir = language === 'fa' ? 'rtl' : 'ltr'
    for (const node of textNodes) {
      if (node.isConnected) translateText(node)
      else textNodes.delete(node)
    }
    for (const element of elements) {
      if (element.isConnected) translateAttributes(element)
      else elements.delete(element)
    }
    translateTree()
  }

  nuxtApp.hook('app:mounted', () => {
    translateTree()
    observer = new MutationObserver(records => {
      const changedText = new Set<Text>()
      const changedAttributes = new Set<Element>()
      const addedRoots = new Set<Element>()
      for (const record of records) {
        if (record.type === 'characterData' && record.target instanceof Text) changedText.add(record.target)
        if (record.type === 'attributes' && record.target instanceof Element) changedAttributes.add(record.target)
        record.addedNodes.forEach(node => {
          if (node instanceof Text) changedText.add(node)
          else if (node instanceof Element) addedRoots.add(node)
        })
        record.removedNodes.forEach(node => {
          if (node instanceof Text) textNodes.delete(node)
          else if (node instanceof Element) {
            const visit = document.createTreeWalker(node, NodeFilter.SHOW_TEXT)
            let child: Node | null
            while ((child = visit.nextNode())) if (child instanceof Text) textNodes.delete(child)
            elements.delete(node)
            node.querySelectorAll('*').forEach(child => elements.delete(child))
          }
        })
      }
      for (const node of changedText) if (node.isConnected) translateText(node)
      for (const element of changedAttributes) if (element.isConnected) translateAttributes(element)
      for (const root of addedRoots) if (root.isConnected) translateTree(root)
    })
    observer.observe(document.body, {
      subtree: true, childList: true, characterData: true, attributes: true,
      attributeFilter: [...translatedAttributes],
    })
  })

  watch(
    () => [d.settings.value.language, d.status.value?.translations] as const,
    () => applyLanguage(),
    { flush: 'post' },
  )

})
