import { invoke } from "@tauri-apps/api/core";
import type {
  Project,
  ProjectSummary,
  CreateProject,
  UpdateProject,
  ProjectFilter,
} from "$lib/types";

export async function createProject(input: CreateProject): Promise<Project> {
  return invoke("create_project", { input });
}

export async function getProject(id: string): Promise<Project> {
  return invoke("get_project", { id });
}

export async function searchProjects(
  filter: ProjectFilter
): Promise<Project[]> {
  return invoke("search_projects", { filter });
}

export async function updateProject(input: UpdateProject): Promise<Project> {
  return invoke("update_project", { input });
}

export async function deleteProject(id: string): Promise<boolean> {
  return invoke("delete_project", { id });
}

export async function listProjects(): Promise<ProjectSummary[]> {
  return invoke("list_projects");
}

export async function getMapMarkers(): Promise<ProjectSummary[]> {
  return invoke("get_map_markers");
}

export async function openFileWithApp(ruta: string): Promise<void> {
  return invoke("open_file_with_app", { ruta });
}

export async function getProjectCount(): Promise<number> {
  return invoke("get_project_count");
}

export async function getDbStats(): Promise<string> {
  return invoke("get_db_stats");
}
