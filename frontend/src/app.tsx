import { Navigate, Route, Routes } from "react-router"
import { EditAgentPage, NewAgentPage } from "@/agents/agent-form-page"
import { ChatPage } from "@/chat/chat-page"
import { Shell } from "@/layout/shell"
import { ActivityPage } from "@/pages/activity-page"
import { HomePage } from "@/pages/home-page"
import { LibraryPage } from "@/pages/library-page"
import { SettingsPage } from "@/pages/settings-page"

export function App() {
  return (
    <Routes>
      <Route element={<Shell />}>
        <Route index element={<HomePage />} />
        <Route path="new-agent" element={<NewAgentPage key="new" />} />
        <Route path="new-agent/main" element={<NewAgentPage key="main" main />} />
        <Route path="agents/:name" element={<ChatPage />} />
        <Route path="agents/:name/edit" element={<EditAgentPage />} />
        <Route path="activity" element={<ActivityPage />} />
        <Route path="library" element={<LibraryPage />} />
        <Route path="settings" element={<SettingsPage />} />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Route>
    </Routes>
  )
}
