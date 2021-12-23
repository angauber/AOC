from bs4 import BeautifulSoup

html = """
  <tbody><tr>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/rightUp.gif" alt="aeroplane" width="123" height="26"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/rightForward.gif" alt="aeroplane" width="123" height="74"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/rightDown.gif" alt="aeroplane" width="123" height="25"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/rightBack.gif" alt="aeroplane" width="123" height="74"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
  </tr>
  <tr>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/upLeft.gif" alt="aeroplane" width="26" height="124"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/upForward.gif" alt="aeroplane" width="75" height="124"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/upRight.gif" alt="aeroplane" width="26" height="124"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
      </tbody></table></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/upBack.gif" alt="aeroplane" width="75" height="124"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
  </tr>
  <tr>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/leftDown.gif" alt="aeroplane" width="123" height="25"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/leftBack.gif" alt="aeroplane" width="123" height="74"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/leftUp.gif" alt="aeroplane" width="123" height="26"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/leftForward.gif" alt="aeroplane" width="123" height="74"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
  </tr>
  <tr>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/downRight.gif" alt="aeroplane" width="26" height="124"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/downBack.gif" alt="aeroplane" width="75" height="124"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/downLeft.gif" alt="aeroplane" width="27" height="124"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/downForward.gif" alt="aeroplane" width="75" height="124"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
  </tr>
  <tr>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/forwardUp.gif" alt="aeroplane" width="65" height="28"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><img src="../../../../geometry/rotations/sampleRotations/forwardRight.gif" alt="aeroplane" width="28" height="65">
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><img src="../../../../geometry/rotations/sampleRotations/forwardDown.gif" alt="aeroplane" width="65" height="28">
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><img src="../../../../geometry/rotations/sampleRotations/forwardLeft.gif" alt="aeroplane" width="28" height="65">
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
  </tr>
  <tr>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/backDown.gif" alt="aeroplane" width="65" height="29"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><img src="../../../../geometry/rotations/sampleRotations/backLeft.gif" alt="aeroplane" width="28" height="65">
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
    <td><p><img src="../../../../geometry/rotations/sampleRotations/backUp.gif" alt="aeroplane" width="65" height="29"></p>
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p>
      <p>&nbsp;</p></td>
    <td><img src="../../../../geometry/rotations/sampleRotations/backRight.gif" alt="aeroplane" width="26" height="65">
        <table width="100" border="1">
          <tbody><tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">1</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">-1</font></td>
          </tr>
          <tr>
            <td><font color="#FF0000">-1</font></td>
            <td><font color="#FF0000">0</font></td>
            <td><font color="#FF0000">0</font></td>
          </tr>
        </tbody></table>
      <p>&nbsp;</p></td>
  </tr>
"""

soup = BeautifulSoup(html, 'html.parser')

tables = [[[int(col.text) for col in row.find_all('td')] for row in table.find_all('tr')] for table in soup.find_all('table')]

print(tables)
