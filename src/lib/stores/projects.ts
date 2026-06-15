import { writable, derived } from "svelte/store";
import type { Project, ProjectSummary, ProjectFilter } from "$lib/types";
import * as api from "$lib/api/projects";

export const projects = writable<ProjectSummary[]>([]);
export const currentProject = writable<Project | null>(null);
export const searchFilter = writable<ProjectFilter>({});
export const isLoading = writable(false);

export const filteredProjects = derived(
  [projects, searchFilter],
  ([$projects, $filter]) => {
    if (!$filter.query) return $projects;
    const q = $filter.query.toLowerCase();
    return $projects.filter(
      (p) =>
        p.nombre.toLowerCase().includes(q) ||
        (p.cliente && p.cliente.toLowerCase().includes(q)) ||
        (p.direccion && p.direccion.toLowerCase().includes(q))
    );
  }
);

export async function loadProjects() {
  isLoading.set(true);
  try {
    const data = await api.listProjects();
    projects.set(data);
  } finally {
    isLoading.set(false);
  }
}

export async function loadProjectDetails(id: string) {
  isLoading.set(true);
  try {
    const data = await api.getProject(id);
    currentProject.set(data);
  } finally {
    isLoading.set(false);
  }
}

export async function createNewProject(
  input: Parameters<typeof api.createProject>[0]
) {
  const project = await api.createProject(input);
  await loadProjects();
  return project;
}

export async function updateExistingProject(
  input: Parameters<typeof api.updateProject>[0]
) {
  const project = await api.updateProject(input);
  currentProject.set(project);
  await loadProjects();
  return project;
}

export async function removeProject(id: string) {
  await api.deleteProject(id);
  currentProject.update((curr) => (curr?.id === id ? null : curr));
  await loadProjects();
}
