import ReactMarkdown, { type Components } from "react-markdown"
import remarkGfm from "remark-gfm"

const link = "text-primary underline underline-offset-2 hover:text-foreground"

/** Images become links, so a reply can't make the browser load an address by itself. */
const components: Components = {
  a: ({ href, children }) => (
    <a href={href} target="_blank" rel="noreferrer" className={link}>
      {children}
    </a>
  ),
  img: ({ src, alt }) => (
    <a href={typeof src === "string" ? src : undefined} target="_blank" rel="noreferrer" className={link}>
      {alt || "Image"}
    </a>
  ),
}

export function Markdown({ children }: { children: string }) {
  return (
    <div className="markdown max-w-[68ch] wrap-anywhere">
      <ReactMarkdown remarkPlugins={[remarkGfm]} components={components}>
        {children}
      </ReactMarkdown>
    </div>
  )
}
