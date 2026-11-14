import { observer } from "mobx-react-lite";
import { Platform, StyleSheet, Text, TextInput, View } from "react-native";
import { vpnStore } from "@control-plane/core/vpn-store";
import { Button } from "../../common/Button";
import { shared } from "../../common/styles";
import { useColors } from "../../common/theme";

/** Opens the file selector of the web view and gives the chosen .ovpn file to the store. */
function chooseProfileFile(): void {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = ".ovpn";
  input.onchange = () => {
    const file = input.files?.[0];
    if (file) void vpnStore.importProfile(file);
  };
  input.click();
}

/** The "add a profile" bar: import from a Pritunl link, or from an .ovpn file (web view only). */
export const AddProfile = observer(function AddProfile() {
  const colors = useColors();
  const isImporting = vpnStore.view?.importing ?? false;
  return (
    <View style={[shared.surface, styles.addBar, { backgroundColor: colors.surface }]}>
      <View style={shared.line}>
        <TextInput
          accessibilityLabel="Pritunl link"
          autoCapitalize="none"
          autoCorrect={false}
          placeholder="pritunl://vpn.example.com/ku/…"
          placeholderTextColor={colors.ink3}
          style={[shared.input, { backgroundColor: colors.fill, color: colors.ink }]}
          value={vpnStore.linkDraft}
          onChangeText={(text) => vpnStore.setLinkDraft(text)}
          onSubmitEditing={() => void vpnStore.importLink()}
        />
        <Button
          label={isImporting ? "Importing…" : "Import link"}
          look="accent"
          disabled={isImporting}
          onPress={() => void vpnStore.importLink()}
        />
        {Platform.OS === "web" && (
          <>
            <Text style={[shared.small, { color: colors.ink3 }]}>or</Text>
            <Button label="Choose an .ovpn file…" onPress={chooseProfileFile} />
          </>
        )}
      </View>
      <Text style={[shared.small, { color: colors.ink3 }]}>
        A link adds each profile that it holds, and it replaces a profile that has the same name.
      </Text>
    </View>
  );
});

const styles = StyleSheet.create({ addBar: { padding: 12, gap: 8, marginBottom: 12 } });
