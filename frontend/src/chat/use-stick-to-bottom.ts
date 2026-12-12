import { useCallback, useEffect, useRef } from "react"

/** Follows new content, unless the user has scrolled up to read. */
export function useStickToBottom() {
  const scroller = useRef<HTMLDivElement>(null)
  const content = useRef<HTMLDivElement>(null)
  const following = useRef(true)
  const lastTop = useRef(0)

  const scrollToBottom = useCallback(() => {
    following.current = true
    scroller.current?.scrollTo({ top: scroller.current.scrollHeight })
  }, [])

  useEffect(() => {
    if (!content.current) return
    const observer = new ResizeObserver(() => {
      if (following.current) scrollToBottom()
    })
    observer.observe(content.current)
    return () => observer.disconnect()
  }, [scrollToBottom])

  const onScroll = useCallback(() => {
    const element = scroller.current
    if (!element) return
    const { scrollTop, scrollHeight, clientHeight } = element
    if (scrollHeight - scrollTop - clientHeight < 80) {
      following.current = true
    } else if (scrollTop < lastTop.current) {
      following.current = false
    }
    lastTop.current = scrollTop
  }, [])

  return { scroller, content, onScroll, scrollToBottom }
}
