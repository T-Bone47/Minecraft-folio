import WorkOpenGraphImage from "@/app/work/opengraph-image";
import { projects } from "@/data/projects";
import { siteIdentity } from "@/data/site";

export const alt = `${siteIdentity.name} — ${projects.length} engineering systems and case studies`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default WorkOpenGraphImage;
