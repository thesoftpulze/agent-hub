import { h } from "vue"
import DefaultTheme from "vitepress/theme-without-fonts"
import "@fontsource-variable/geist"
import "@fontsource-variable/geist-mono"
import "./style.css"
import Maker from "./maker.vue"

export default {
  extends: DefaultTheme,
  Layout: () => h(DefaultTheme.Layout, null, { "doc-footer-before": () => h(Maker) }),
}
