using UnityEditor;
using UnityEditor.SceneManagement;

// Opens the dojo scene on first load so Spawn lands on the robot instead
// of an empty untitled scene. Only fires when no scene is open.
[InitializeOnLoad]
public static class OpenDojoOnLoad
{
    static OpenDojoOnLoad()
    {
        EditorApplication.delayCall += () =>
        {
            var scene = EditorSceneManager.GetActiveScene();
            if (!scene.IsValid() || string.IsNullOrEmpty(scene.path))
            {
                EditorSceneManager.OpenScene(
                    "Assets/Saschirob/saschirob-dojo.unity",
                    OpenSceneMode.Single);
            }
        };
    }
}
