import { useCallback, useEffect, useRef } from "react"

/** Follows new content, unless the user has scrolled up to read. */
export function useStickToBottom() {
  const scroller = useRef<HTMLDivElement>(null)
  const content = useRef<HTMLDivElement>(null)
  const following = useRef(true)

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
    if (element) {
      following.current = element.scrollHeight - element.scrollTop - element.clientHeight < 80
    }
  }, [])

  return { scroller, content, onScroll, scrollToBottom }
}
