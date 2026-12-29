import java.sql.*;
/** As m5.py, with the JDBC driver: which call has the error of row E, by the rows of a fetch (setFetchSize); 0 is executeQuery. */
public class J3 {
  static Connection c;
  static String when(String t,int size,int kind,boolean ref){return when(t,size,kind,ref,false);}
  static String when(String t,int size,int kind,boolean ref,boolean first){
    StringBuilder b=new StringBuilder();
    try(PreparedStatement s=ref?c.prepareCall("BEGIN OPEN ? FOR "+t+"; END;"):c.prepareStatement(t,kind,ResultSet.CONCUR_READ_ONLY)){
      ResultSet r;
      if(ref){if(first)s.setFetchSize(size);((CallableStatement)s).registerOutParameter(1,Types.REF_CURSOR);s.execute();r=((CallableStatement)s).getObject(1,ResultSet.class);r.setFetchSize(size);}
      else{s.setFetchSize(size);r=s.executeQuery();}
      for(int i=1;i<10;i++){try{b.append(r.next()?"1 ":"0 ");}catch(SQLException e){b.append("0:"+e.getErrorCode()+" ");if(i>1&&b.toString().split(":").length>2)break;}}
    }catch(SQLException e){return b+"execute "+e.getErrorCode();}
    return b.toString();
  }
  public static void main(String[] a)throws Exception{
    c=DriverManager.getConnection("jdbc:oracle:thin:@//localhost:1521/FREEPDB1","T0911","T0911");c.setAutoCommit(false);
    try(Statement s=c.createStatement()){s.execute("CREATE TABLE N6 (K NUMBER)");for(int k=1;k<9;k++)s.execute("INSERT INTO N6 VALUES ("+k+")");}
    for(int size:new int[]{1,2,3,5})for(int bad:new int[]{1,2,3,4,5,6,8}){
      System.out.println("size "+size+" error in row "+bad+" | "+when("SELECT 10/(K-"+bad+") FROM N6",size,ResultSet.TYPE_FORWARD_ONLY,false));
      System.out.println("size "+size+" error in row "+bad+" cursor variable | "+when("SELECT 10/(K-"+bad+") FROM N6",size,0,true));
      System.out.println("size "+size+" error in row "+bad+" cursor variable, the size given to the statement of the block first | "+when("SELECT 10/(K-"+bad+") FROM N6",size,0,true,true));
      System.out.println("size "+size+" error in row "+bad+" scrollable | "+when("SELECT 10/(K-"+bad+") FROM N6",size,ResultSet.TYPE_SCROLL_INSENSITIVE,false));
    }
    try(Statement s=c.createStatement()){s.execute("DROP TABLE N6 PURGE");}
  }
}
