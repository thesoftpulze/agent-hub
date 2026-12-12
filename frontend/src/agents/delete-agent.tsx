import { useNavigate } from "react-router"
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/components/ui/alert-dialog"
import { Button } from "@/components/ui/button"
import { useDeleteAgent } from "@/lib/queries"

export function DeleteAgent({
  name,
  ownWorkspace,
}: {
  name: string
  ownWorkspace: boolean
}) {
  const navigate = useNavigate()
  const remove = useDeleteAgent()
  return (
    <AlertDialog>
      <AlertDialogTrigger asChild>
        <Button type="button" variant="destructive" className="ml-auto" disabled={remove.isPending}>
          Delete agent
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Delete {name}?</AlertDialogTitle>
          <AlertDialogDescription>
            {ownWorkspace
              ? "This removes the agent, its instructions, the files in its workspace and its chat history."
              : "This removes the agent, its instructions and its chat history. The project folder it works in is kept."}{" "}
            It can't be undone.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            onClick={() =>
              remove.mutate(name, { onSuccess: () => void navigate("/", { replace: true }) })
            }
          >
            Delete agent
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}
