import { FILES_OF_THE_REPOSITORY } from "hanji-web/configuration-files";
import { FOLDER_OF_THE_LANDING } from "hanji-web/folders";
import { writeTheLanding } from "hanji-web/writing-the-landing";

try {
  console.log(writeTheLanding(FILES_OF_THE_REPOSITORY, FOLDER_OF_THE_LANDING));
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
}
